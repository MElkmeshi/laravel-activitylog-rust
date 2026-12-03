mod common;

use laravel::{
    Application, db,
    model::{create, model},
    testing::MakesConsoleRequests,
    time::Timestamp,
};
use serde_json::Value;
use spatie_activitylog::*;

#[model(table = "tenant_activities", connection = "audit")]
pub struct TenantActivity {
    pub id: i64,
    pub log_name: Option<String>,
    pub description: String,
    pub subject_type: Option<String>,
    pub subject_id: Option<String>,
    pub causer_type: Option<String>,
    pub causer_id: Option<String>,
    pub event: Option<String>,
    pub attribute_changes: Value,
    pub properties: Value,
    pub tenant: String,
    pub created_at: Timestamp,
}

impl ActivityRecord for TenantActivity {
    async fn insert_activity(_: &Config, draft: &ActivityDraft) -> Result<i64> {
        let activity = create!(TenantActivity {
            log_name: draft.log_name.clone(),
            description: draft.description.clone(),
            subject_type: draft.subject.as_ref().map(|r| r.kind.clone()),
            subject_id: draft.subject.as_ref().map(|r| r.id.clone()),
            causer_type: draft.causer.as_ref().map(|r| r.kind.clone()),
            causer_id: draft.causer.as_ref().map(|r| r.id.clone()),
            event: draft.event.clone(),
            attribute_changes: Value::Object(draft.attribute_changes.clone()),
            properties: Value::Object(draft.properties.clone()),
            tenant: "spatie",
            created_at: draft.created_at,
        })
        .await?;
        Ok(activity.id)
    }

    async fn clean_activities(_: &Config, cutoff: Timestamp, log: Option<&str>) -> Result<u64> {
        let mut query = Self::query()
            .filter(Self::tenant.eq("spatie"))
            .filter(Self::created_at.lt(cutoff));
        if let Some(log) = log {
            query = query.filter(Self::log_name.eq(log.to_owned()));
        }
        Ok(query.delete().await?)
    }
}

fn application() -> Application {
    let directory = tempfile::tempdir().unwrap();
    let audit_url = format!(
        "sqlite://{}?mode=rwc",
        directory.path().join("audit.sqlite").display()
    );
    Application::configure()
        .for_testing(directory.path())
        .with_env("DB_CONNECTION", "sqlite")
        .with_env("DATABASE_URL", "sqlite::memory:")
        .with_providers(|providers| {
            providers.add(service_provider_with_model::<TenantActivity>().without_migrations());
        })
        .with_migrations(common::test_migrations())
        .with_events(|events, _| {
            observe_with_model::<common::Code, TenantActivity>(events);
        })
        .with_config(move |config, _| {
            config.database.add_connection(
                "audit",
                laravel::config::database::ConnectionConfig::new(audit_url),
            );
        })
        .with_services(move |services| {
            services.instance(directory);
        })
        .booted(|_| async {
            db::connection("audit")?
                .schema()
                .create("tenant_activities", |table| {
                    table.id();
                    for field in [
                        "log_name",
                        "subject_type",
                        "subject_id",
                        "causer_type",
                        "causer_id",
                        "event",
                    ] {
                        table.string(field).nullable();
                    }
                    table.text("description");
                    table.json("attribute_changes");
                    table.json("properties");
                    table.string("tenant");
                    table.timestamp("created_at");
                })
                .await?;
            Ok(())
        })
        .create()
}

// Ported from PHP CustomActivityModelTest and CustomDatabaseConnectionActivityModelTest.
#[laravel::test(app = application)]
async fn provider_observers_buffer_queries_and_cleanup_use_the_custom_native_model(
    app: Application,
) -> laravel::Result<()> {
    app.command("migrate --force --no-interaction")
        .await
        .assert_successful();
    let events = laravel::event::fake().only::<laravel::model::Created<TenantActivity>>();
    let logger = app.resolve::<ModelActivityLog<TenantActivity>>().await;
    create!(common::Code {
        id: "007",
        title: "Custom activity"
    })
    .await?;
    events.assert_dispatched_times::<laravel::model::Created<TenantActivity>>(1);
    let rows = logger
        .query(&ActivityQuery::default().for_subject(ModelRef::new("code", "007")))
        .await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].tenant, "spatie");
    assert_eq!(rows[0].event.as_deref(), Some("created"));
    assert!(
        !db::connection("sqlite")?
            .schema()
            .has_table("activity_log")
            .await?
    );
    let buffered = ModelActivityLog::<TenantActivity>::for_model(Config {
        buffer: BufferConfig { enabled: true },
        ..Config::default()
    });
    buffered
        .activity()
        .created_at("2000-01-01T00:00:00Z".parse()?)
        .log("buffered custom")
        .await?;
    assert_eq!(buffered.flush().await?, 1);
    events.assert_dispatched_times::<laravel::model::Created<TenantActivity>>(2);
    assert_eq!(TenantActivity::query().count().await?, 2);
    TenantActivity::query()
        .filter(TenantActivity::description.eq("buffered custom"))
        .update()
        .tenant("another tenant")
        .await?;
    assert_eq!(buffered.clean(1, None).await?, 0);
    buffered
        .activity()
        .created_at("2000-01-01T00:00:00Z".parse()?)
        .log("expired spatie activity")
        .await?;
    assert_eq!(buffered.flush().await?, 1);
    app.command("activitylog:clean --days=1")
        .await
        .assert_successful()
        .assert_error_output_contains("Deleted 1 record(s)");
    assert_eq!(TenantActivity::query().count().await?, 2);
    assert_eq!(
        logger.query(&ActivityQuery::default()).await?[0].description,
        "created"
    );
    assert_eq!(
        logger.query(&ActivityQuery::default()).await?[1].tenant,
        "another tenant"
    );
    Ok(())
}
