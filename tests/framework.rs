mod common;

use common::*;
use laravel::{
    db,
    model::{create, update},
    testing::MakesConsoleRequests,
};
use serde_json::json;
use spatie_activitylog::*;

#[tokio::test]
async fn native_models_emit_created_dirty_updated_and_deleted_activities() -> laravel::Result<()> {
    let (_dir, app) = app().await?;
    app.scope(async || -> laravel::Result<()> {
        let mut article = create!(Article { title: "Original", other: "untracked", secret: "private", meta: json!({"tracked":1, "ignored":true}) }).await?;
        update!(article { title: "Edited", other: "different", meta: json!({"tracked":2, "ignored":true}) }).await?;
        update!(article { title: "Edited" }).await?;
        update!(article { other: "not logged" }).await?;
        let reference = ModelRef::of(&article);
        let id = article.id;
        article.delete().await?;
        let rows = Activity::query().order_by(Activity::id).get().await?;
        assert_eq!(rows.len(), 3);
        assert_eq!(rows.iter().map(|r| r.event.as_deref().unwrap()).collect::<Vec<_>>(), ["created", "updated", "deleted"]);
        assert_eq!(rows[0].subject(), Some(reference));
        assert_eq!(rows[0].attribute_changes, json!({"attributes":{"title":"Original", "meta":{"tracked":1}}}));
        assert_eq!(rows[1].attribute_changes, json!({"old":{"title":"Original", "meta":{"tracked":1}}, "attributes":{"title":"Edited", "meta":{"tracked":2}}}));
        assert_eq!(rows[2].attribute_changes, json!({"old":{"title":"Edited", "meta":{"tracked":2}}}));
        assert_eq!(rows[1].properties["hook"], "updated");
        assert!(Article::find(id).await?.is_none());
        Ok(())
    }).await
}

#[tokio::test]
async fn uuid_string_keys_and_unobserved_bulk_writes_use_framework_contracts() -> laravel::Result<()>
{
    let (_dir, app) = app().await?;
    app.scope(async || -> laravel::Result<()> {
        let document = create!(Document { title: "UUID" }).await?;
        let code = create!(Code {
            id: "007",
            title: "String"
        })
        .await?;
        let rows = Activity::query().order_by(Activity::id).get().await?;
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0].subject_id.as_deref(),
            Some(document.id.to_string().as_str())
        );
        assert_eq!(rows[0].subject_type.as_deref(), Some("document"));
        assert_eq!(rows[1].subject_id.as_deref(), Some("007"));
        assert_eq!(rows[1].subject_type.as_deref(), Some("code"));
        Code::query()
            .filter(Code::id.eq(code.id))
            .update()
            .title("Bulk")
            .await?;
        assert_eq!(Activity::query().count().await?, 2);
        laravel::model::without_events(async {
            create!(Code {
                id: "008",
                title: "Quiet"
            })
            .await
        })
        .await?;
        assert_eq!(Activity::query().count().await?, 2);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn real_migrator_records_once_and_native_cleanup_command_validates_input()
-> laravel::Result<()> {
    let (_dir, app) = app().await?;
    app.command("migrate --force --no-interaction")
        .await
        .assert_successful();
    app.scope(async || -> laravel::Result<()> {
        assert_eq!(db::table("migrations").count().await?, 2);
        let logger = ActivityLog::default();
        logger
            .activity()
            .created_at("2000-01-01T00:00:00Z".parse()?)
            .in_log("security")
            .log("old")
            .await?;
        logger.activity().in_log("security").log("recent").await?;
        logger
            .activity()
            .created_at("2000-01-01T00:00:00Z".parse()?)
            .in_log("other")
            .log("other")
            .await?;
        Ok(())
    })
    .await?;
    app.command("activitylog:clean security --days=1")
        .await
        .assert_successful()
        .assert_error_output_contains("Deleted 1 record(s)");
    app.command("activitylog:clean --days=0")
        .await
        .assert_failed();
    app.command("activitylog:clean --days=wrong")
        .await
        .assert_failed();
    app.scope(async || -> laravel::Result<()> {
        assert_eq!(Activity::query().count().await?, 2);
        Ok(())
    })
    .await
}

#[tokio::test]
async fn cleanup_keeps_cutoff_and_requires_force_in_production() -> laravel::Result<()> {
    let (_dir, app) = common::app_env("production").await?;
    app.travel_to("2026-11-30T12:00:00Z".parse::<laravel::time::Timestamp>()?);
    app.scope(async || -> laravel::Result<()> {
        let logger = ActivityLog::default();
        for (time, name) in [
            ("2026-11-29T11:59:59Z", "older"),
            ("2026-11-29T12:00:00Z", "cutoff"),
            ("2026-11-29T12:00:01Z", "newer"),
        ] {
            logger
                .activity()
                .created_at(time.parse()?)
                .log(name)
                .await?;
        }
        Ok(())
    })
    .await?;
    app.command("activitylog:clean --days=1")
        .await
        .assert_failed()
        .assert_error_output_contains("Use --force");
    app.scope(async || -> laravel::Result<()> {
        assert_eq!(Activity::query().count().await?, 3);
        Ok(())
    })
    .await?;
    app.command("activitylog:clean --days=1 --force")
        .await
        .assert_successful();
    app.scope(async || -> laravel::Result<()> {
        let rows = Activity::query().order_by(Activity::id).get().await?;
        assert_eq!(
            rows.iter()
                .map(|row| row.description.as_str())
                .collect::<Vec<_>>(),
            ["cutoff", "newer"]
        );
        Ok(())
    })
    .await
}

#[tokio::test]
async fn database_queue_worker_triggers_real_orm_observers() -> laravel::Result<()> {
    let (_dir, app) = app().await?;
    app.scope(async || -> laravel::Result<()> {
        let article = create!(Article {
            title: "Before worker",
            other: "",
            secret: "",
            meta: json!({"tracked":1})
        })
        .await?;
        RenameArticle { id: article.id }.dispatch().await?;
        assert_eq!(db::table("jobs").count().await?, 1);
        assert_eq!(
            Article::find_or_fail(article.id).await?.title,
            "Before worker"
        );
        Ok(())
    })
    .await?;
    app.command("queue:work --stop-when-empty")
        .await
        .assert_successful();
    app.scope(async || -> laravel::Result<()> {
        assert_eq!(db::table("jobs").count().await?, 0);
        assert_eq!(db::table("failed_jobs").count().await?, 0);
        assert_eq!(Article::find_or_fail(1).await?.title, "From worker");
        let rows = Activity::query()
            .filter(Activity::event.eq("updated"))
            .get()
            .await?;
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].attribute_changes,
            json!({"old":{"title":"Before worker"}, "attributes":{"title":"From worker"}})
        );
        Ok(())
    })
    .await
}

#[tokio::test]
async fn provider_uses_transient_state_and_rejects_automatic_buffers() -> laravel::Result<()> {
    let (_dir, app) = app().await?;
    app.scope(async || -> laravel::Result<()> {
        let first = app.resolve::<ActivityLog>().await;
        first.default_causer(Some(ModelRef::new("user", 7)));
        first.disable_logging();
        let next = app.resolve::<ActivityLog>().await;
        assert!(next.is_enabled());
        next.activity().log("new resolution").await?;
        assert_eq!(Activity::query().first().await?.unwrap().causer(), None);
        Ok(())
    })
    .await?;
    let dir = tempfile::tempdir()?;
    let bad = laravel::Application::configure()
        .for_testing(dir.path())
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.set(Config {
                buffer: BufferConfig { enabled: true },
                ..Config::default()
            });
        })
        .create();
    assert!(
        bad.boot()
            .await
            .unwrap_err()
            .to_string()
            .contains("explicitly owned")
    );
    Ok(())
}

#[laravel::test]
async fn native_environment_validation_and_application_config_precedence() -> laravel::Result<()> {
    let directory = tempfile::tempdir()?;
    let disabled = laravel::Application::configure()
        .for_testing(directory.path())
        .with_env("ACTIVITYLOG_ENABLED", "false")
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .create();
    assert!(!disabled.config().section::<Config>().enabled);
    disabled.boot().await?;
    let overridden = laravel::Application::configure()
        .for_testing(directory.path())
        .with_env("ACTIVITYLOG_ENABLED", "false")
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.set(Config::default());
        })
        .create();
    assert!(overridden.config().section::<Config>().enabled);
    overridden.boot().await?;
    let invalid = laravel::Application::configure()
        .for_testing(directory.path())
        .with_env("ACTIVITYLOG_ENABLED", "perhaps")
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .try_create();
    assert!(
        invalid
            .expect_err("invalid environment should reject application creation")
            .to_string()
            .contains("ACTIVITYLOG_ENABLED")
    );
    let buffered = laravel::Application::configure()
        .for_testing(directory.path())
        .with_env("ACTIVITYLOG_BUFFER_ENABLED", "true")
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .create();
    assert!(
        buffered
            .boot()
            .await
            .unwrap_err()
            .to_string()
            .contains("explicitly owned")
    );
    Ok(())
}
