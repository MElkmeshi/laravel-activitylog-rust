use crate::{ActivityLog, ActivityModel, Config, migrations};
use laravel::{
    config::{Config as AppConfig, Env},
    console::Console,
    container::{Container, Inject, Registrar},
    event::{Dispatcher, Event},
    foundation::ServiceProvider,
    model::{Created, Deleted, Updated},
};

/// Installs native migrations, a transient logger, config and the cleanup command.
#[derive(Debug, Default)]
pub struct ActivitylogServiceProvider;

impl ActivitylogServiceProvider {
    /// Register once per model. Listeners run synchronously in the model's transaction.
    pub fn observe<M: ActivityModel>(events: &mut Dispatcher) {
        events.listen_at_dispatch(
            async |event: Event<Created<M>>, logger: Inject<ActivityLog>| -> laravel::Result<()> {
                logger.record_event(&event.model, "created", None).await?;
                Ok(())
            },
        );
        events.listen_at_dispatch(
            async |event: Event<Updated<M>>, logger: Inject<ActivityLog>| -> laravel::Result<()> {
                let old = event.model.activity_old_snapshot(&event.changes)?;
                logger
                    .record_event(&event.model, "updated", Some(&old))
                    .await?;
                Ok(())
            },
        );
        events.listen_at_dispatch(
            async |event: Event<Deleted<M>>, logger: Inject<ActivityLog>| -> laravel::Result<()> {
                logger.record_event(&event.model, "deleted", None).await?;
                Ok(())
            },
        );
    }
}

impl ServiceProvider for ActivitylogServiceProvider {
    fn config(&self, config: &mut AppConfig, _: &Env) {
        config.set(Config::default());
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<Config>().clone();
        // A transient logger cannot leak causers or switches between requests.
        app.bind(move |_| {
            let config = config.clone();
            async move { Ok(ActivityLog::new(config)) }
        });
        app.migrations().add(migrations());
        app.commands().add::<clean_activitylog>();
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let logger = app.resolve::<ActivityLog>().await?;
        if logger.config.buffer.enabled {
            return Err(crate::Error::Invalid("automatic observers require immediate logging; use an explicitly owned ActivityLog for buffering and call flush().await".into()).into());
        }
        Ok(())
    }
}

/// Delete old activities, optionally restricted to one log.
#[laravel::console::command("activitylog:clean")]
pub async fn clean_activitylog(
    log: Option<String>,
    #[arg(long)] days: Option<u32>,
    #[arg(long)] force: bool,
    console: &mut Console,
    logger: Inject<ActivityLog>,
) -> laravel::Result<u8> {
    if laravel::config::config().app.env.as_str() == "production" && !force {
        console.error("Use --force to clean the activity log in production.");
        return Ok(1);
    }
    let count = logger
        .clean(
            days.unwrap_or(logger.config.clean_after_days),
            log.as_deref(),
        )
        .await?;
    console.info(format!("Deleted {count} record(s) from the activity log."));
    Ok(0)
}
