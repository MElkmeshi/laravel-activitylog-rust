use crate::{
    Activity, ActivityModel, ActivityRecord, CleanActivityLog, Config, ModelActivityLog, migrations,
};
use laravel::{
    container::Inject,
    event::{Dispatcher, Event},
    foundation::ServiceProvider,
    model::{Created, Deleted, Updated},
};
use spatie_package_tools::Package;

/// Install configuration, migrations, a transient logger and the cleanup command.
pub fn service_provider() -> impl ServiceProvider {
    service_provider_with_model::<Activity>()
}

/// Install an application-defined native activity model.
/// The application owns its schema and registers observers with `observe_with_model`.
pub fn service_provider_with_model<M: ActivityRecord>() -> impl ServiceProvider {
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
            if logger.config.buffer.enabled {
                return Err(crate::Error::Invalid("automatic observers require immediate logging; use an explicitly owned ActivityLog for buffering and call flush().await".into()).into());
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
