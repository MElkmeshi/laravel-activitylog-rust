mod common;

use laravel::{Application, model::create, testing::MakesConsoleRequests};
use spatie_activitylog::*;

struct ModelCreated;

fn application() -> Application {
    let directory = tempfile::tempdir().unwrap();
    Application::configure()
        .for_testing(directory.path())
        .with_env("DB_CONNECTION", "sqlite")
        .with_env("DATABASE_URL", "sqlite::memory:")
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_migrations(common::test_migrations())
        .with_events(|events, _| {
            observe::<common::Code>(events);
            events.listen_at_dispatch(
                async |_: laravel::event::Event<laravel::model::Created<common::Code>>| {
                    laravel::event::dispatch(ModelCreated).await
                },
            );
        })
        .with_services(move |services| {
            services.instance(directory);
        })
        .create()
}

#[laravel::test(app = application)]
async fn native_container_override_applies_logger_hooks_to_model_observers(
    app: Application,
) -> laravel::Result<()> {
    app.command("migrate --force --no-interaction")
        .await
        .assert_successful();
    let logger = ActivityLog::default();
    logger.before_logging(std::sync::Arc::new(|draft| {
        draft
            .properties
            .insert("policy".into(), "application".into());
        Ok(())
    }));
    app.swap(logger);
    create!(common::Code {
        id: "010",
        title: "Configured hook"
    })
    .await?;
    let rows = Activity::all().await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].properties["policy"], "application");
    Ok(())
}

// Ported from PHP Support/CauserResolverTest and ActivityLoggerTest.
#[laravel::test(app = application)]
async fn causer_scopes_cover_observers_restore_after_errors_and_resolve_lazily(
    app: Application,
) -> laravel::Result<()> {
    app.command("migrate --force --no-interaction")
        .await
        .assert_successful();
    let logger = ActivityLog::default();
    logger.default_causer(Some(ModelRef::new("user", 1)));
    let pending = logger.activity();
    with_causer(Some(ModelRef::new("user", 2)), async {
        pending.log("lazy").await?;
        create!(common::Code {
            id: "007",
            title: "Observed"
        })
        .await?;
        let result: Result<()> = with_causer(None, async {
            logger.activity().log("anonymous scope").await?;
            Err(Error::Invalid("stop".into()))
        })
        .await;
        assert!(result.is_err());
        logger
            .activity()
            .caused_by_anonymous()
            .log("explicit anonymous")
            .await?;
        logger
            .activity()
            .caused_by(ModelRef::new("user", 3))
            .log("explicit actor")
            .await?;
        logger
            .activity()
            .tap(|draft| {
                assert_eq!(draft.causer, Some(ModelRef::new("user", 2)));
                draft.causer = Some(ModelRef::new("user", 4));
                Ok(())
            })?
            .log("tap")
            .await?;
        logger.activity().log("restored scope").await?;
        Ok::<(), laravel::Error>(())
    })
    .await?;
    logger.activity().log("restored default").await?;
    let rows = logger.query(&ActivityQuery::default()).await?;
    assert_eq!(
        rows.iter().map(Activity::causer).collect::<Vec<_>>(),
        [
            Some(ModelRef::new("user", 2)),
            Some(ModelRef::new("user", 2)),
            None,
            None,
            Some(ModelRef::new("user", 3)),
            Some(ModelRef::new("user", 4)),
            Some(ModelRef::new("user", 2)),
            Some(ModelRef::new("user", 1)),
        ]
    );
    Ok(())
}

#[laravel::test(app = application)]
async fn without_logging_preserves_other_model_listeners_and_previous_disabled_state(
    app: Application,
) -> laravel::Result<()> {
    app.command("migrate --force --no-interaction")
        .await
        .assert_successful();
    let logger = ActivityLog::default();
    let events = laravel::event::fake().only::<ModelCreated>();
    without_logging(async {
        logger.activity().log("skip manual").await?;
        create!(common::Code {
            id: "008",
            title: "still created"
        })
        .await?;
        let result: Result<()> =
            without_logging(async { Err(Error::Invalid("stop".into())) }).await;
        assert!(result.is_err());
        assert!(!logger.is_enabled());
        Ok::<(), laravel::Error>(())
    })
    .await?;
    events.assert_dispatched::<ModelCreated>();
    assert!(logger.is_enabled());
    logger.disable_logging();
    without_logging(async {}).await;
    assert!(!logger.is_enabled());
    logger.enable_logging();
    create!(common::Code {
        id: "009",
        title: "log again"
    })
    .await?;
    logger.activity().log("restored").await?;
    let rows = logger.query(&ActivityQuery::default()).await?;
    assert_eq!(
        rows.iter()
            .map(|row| row.description.as_str())
            .collect::<Vec<_>>(),
        ["created", "restored"]
    );
    Ok(())
}

#[laravel::test(app = application)]
async fn concurrent_scopes_do_not_share_causers_or_logging_switches(
    app: Application,
) -> laravel::Result<()> {
    app.command("migrate --force --no-interaction")
        .await
        .assert_successful();
    let logger = ActivityLog::default();
    let (disabled, enabled) = tokio::join!(
        without_logging(with_causer(Some(ModelRef::new("user", 9)), async {
            tokio::task::yield_now().await;
            logger.is_enabled()
        })),
        with_causer(Some(ModelRef::new("user", 5)), async {
            tokio::task::yield_now().await;
            logger.activity().log("concurrent").await
        })
    );
    assert!(!disabled);
    assert!(enabled?.is_some());
    assert_eq!(
        logger.query(&ActivityQuery::default()).await?[0].causer(),
        Some(ModelRef::new("user", 5))
    );
    Ok(())
}
