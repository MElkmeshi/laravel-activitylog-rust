use crate::{
    Activity, ActivityModel, ActivityRecord, CleanActivityLog, Config, ModelActivityLog, migrations,
};
use laravel::{
    container::Inject,
    event::{Dispatcher, Event},
    model::{Created, Deleted, Updated},
};
use spatie_package_tools::Package;

/// Install configuration, migrations, a transient logger and the cleanup command.
/// Call `.without_migrations()` when the application owns the schema.
pub fn service_provider() -> Package {
    service_provider_with_model::<Activity>()
}

/// Install an application-defined native activity model.
/// The application owns its schema and registers observers with `observe_with_model`.
/// Call `.without_migrations()` to skip the bundled `activity_log` migration.
pub fn service_provider_with_model<M: ActivityRecord>() -> Package {
    Package::new("activitylog")
        .config(|config, env| {
            config.set(Config {
                enabled: env.get("ACTIVITYLOG_ENABLED").unwrap_or(true),
                table_name: M::META.table.into(),
                database_connection: M::META.connection.map(str::to_owned),
                buffer: crate::BufferConfig {
                    enabled: env.get("ACTIVITYLOG_BUFFER_ENABLED").unwrap_or(false),
                },
                ..Config::default()
            });
        })
        .migrations(migrations())
        .command::<CleanActivityLog<M>>()
        .register(|app| {
            let config = app.config().section::<Config>().clone();
            app.bind(move |_| {
                let config = config.clone();
                async move { Ok(ModelActivityLog::<M>::new(config)) }
            });
        })
        .boot(|app| async move {
            let logger = app.resolve::<ModelActivityLog<M>>().await?;
            if logger.config().buffer.enabled {
                return Err(crate::Error::BufferedObservers.into());
            }
            Ok(())
        })
}

/// Observe one model's native lifecycle events synchronously in its transaction.
pub fn observe<M: ActivityModel>(events: &mut Dispatcher) {
    observe_with_model::<M, Activity>(events);
}

/// Observe lifecycle events using the selected application activity model.
pub fn observe_with_model<M: ActivityModel, A: ActivityRecord>(events: &mut Dispatcher) {
    events.listen_at_dispatch(
        async |event: Event<Created<M>>,
               logger: Inject<ModelActivityLog<A>>|
               -> laravel::Result<()> {
            logger.record_event(&event.model, "created", None).await?;
            Ok(())
        },
    );
    events.listen_at_dispatch(
        async |event: Event<Updated<M>>,
               logger: Inject<ModelActivityLog<A>>|
               -> laravel::Result<()> {
            let old = event.model.activity_old_snapshot(&event.changes)?;
            logger
                .record_event(&event.model, "updated", Some(&old))
                .await?;
            Ok(())
        },
    );
    events.listen_at_dispatch(
        async |event: Event<Deleted<M>>,
               logger: Inject<ModelActivityLog<A>>|
               -> laravel::Result<()> {
            logger.record_event(&event.model, "deleted", None).await?;
            Ok(())
        },
    );
}
