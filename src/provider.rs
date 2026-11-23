use crate::{ActivityLog, ActivityModel, Causer, Config, LoggedModels};
use spatie_laravel_contracts::{
    Command, CommandOutput, Error, Lifetime, Result, Runtime, ServiceProvider, bind,
    database::{ConnectionFactory, Connections},
    orm::{Authentication, ModelRegistry},
    resolve,
};
use std::sync::Arc;

pub use spatie_laravel_contracts::database::DatabaseFactory;

fn database_factory(runtime: &dyn Runtime, connection: Option<&str>) -> Result<ConnectionFactory> {
    match connection {
        Some(connection) => resolve::<Connections>(runtime.container())?.factory(connection),
        None => Ok(resolve::<DatabaseFactory>(runtime.container())?.0.clone()),
    }
}

pub struct ActivitylogServiceProvider;
impl ActivitylogServiceProvider {
    /// Register once at application boot, not at each persistence call.
    pub fn observe<M: ActivityModel + 'static>(
        runtime: &mut dyn Runtime,
        morph: &str,
    ) -> Result<()> {
        runtime.models_mut().register::<M>(morph)?;
        runtime
            .models_mut()
            .observe::<M>(|database, runtime, model, event, old| {
                let logger = resolve::<ActivityLog>(runtime.container())?;
                LoggedModels::new(database, &logger)
                    .with_registry(runtime.models())
                    .record_event(model, event, old)?;
                Ok(())
            });
        Ok(())
    }
}
impl ServiceProvider for ActivitylogServiceProvider {
    fn register(&self, runtime: &mut dyn Runtime) -> Result<()> {
        runtime
            .config_mut()
            .defaults("activitylog", serde_json::to_value(Config::default())?)?;
        let mut config: Config = serde_json::from_value(
            runtime
                .config()
                .get("activitylog")
                .ok_or_else(|| Error::NotFound("activitylog config".into()))?,
        )?;
        if config.default_auth_driver.is_none() {
            config.default_auth_driver = runtime
                .config()
                .get("auth.defaults.guard")
                .and_then(|value| value.as_str().map(str::to_owned));
        }
        bind::<ActivityLog, _>(
            runtime.container_mut(),
            Lifetime::Scoped,
            move |container| {
                let mut logger =
                    ActivityLog::new(config.clone())
                        .with_registry(resolve::<ModelRegistry>(container)?);
                if let Some(connection) = &config.database_connection {
                    logger = logger.with_connection_factory(
                        resolve::<Connections>(container)?.factory(connection)?,
                    );
                }
                let auth = resolve::<Authentication>(container)?;
                logger.resolve_using(Arc::new(move |input, guard| match input {
                    Some(Causer::Model(model)) => Ok(Some(model.clone())),
                    Some(Causer::Id(id)) => auth
                        .user(guard.unwrap_or("web"), Some(id.clone().into()))
                        .map(Some)
                        .ok_or_else(|| {
                            Error::NotFound(format!(
                                "authentication provider for {}",
                                guard.unwrap_or("web")
                            ))
                        }),
                    None => Ok(auth.user(guard.unwrap_or("web"), None)),
                }));
                Ok(logger)
            },
        )?;
        runtime.lifecycle_mut().terminating(Arc::new(|runtime| {
            let logger = resolve::<ActivityLog>(runtime.container())?;
            if !logger.has_pending() {
                return Ok(());
            }
            let factory = database_factory(runtime, logger.config.database_connection.as_deref())?;
            logger.flush(&mut *factory()?)?;
            Ok(())
        }));
        runtime
            .commands_mut()
            .register(Arc::new(CleanActivitylogCommand))
    }
}

pub struct CleanActivitylogCommand;
impl Command for CleanActivitylogCommand {
    fn name(&self) -> &'static str {
        "activitylog:clean"
    }
    fn run(&self, runtime: &dyn Runtime, args: &[String]) -> Result<CommandOutput> {
        let logger = resolve::<ActivityLog>(runtime.container())?;
        let mut days = logger.config.clean_after_days;
        let mut log = None;
        let mut force = false;
        let invalid = || {
            Ok(CommandOutput {
                exit_code: 1,
                stdout: "The days option must be a positive integer.\n".into(),
            })
        };
        let mut args = args.iter();
        while let Some(argument) = args.next() {
            if argument == "--force" {
                force = true;
                continue;
            }
            if argument == "--days" || argument.starts_with("--days=") {
                let value = if argument == "--days" {
                    args.next().map(String::as_str)
                } else {
                    argument.strip_prefix("--days=")
                };
                let Some(parsed) = value
                    .and_then(|value| value.parse::<u32>().ok())
                    .filter(|value| *value > 0)
                else {
                    return invalid();
                };
                days = parsed;
                continue;
            }
            if argument.starts_with('-') || log.is_some() {
                return Err(Error::Invalid(format!("unexpected argument: {argument}")));
            }
            log = Some(argument.as_str());
        }
        if days == 0 {
            return invalid();
        }
        if runtime
            .config()
            .get("app.env")
            .and_then(|value| value.as_str().map(str::to_owned))
            .as_deref()
            == Some("production")
            && !force
        {
            return Ok(CommandOutput {
                exit_code: 1,
                stdout: "Use --force to clean the activity log in production.\n".into(),
            });
        }
        let factory = database_factory(runtime, logger.config.database_connection.as_deref())?;
        let mut database = factory()?;
        let count = logger.clean(&mut *database, days, log)?;
        Ok(CommandOutput {
            exit_code: 0,
            stdout: format!(
                "Cleaning activity log...\nDeleted {count} record(s) from the activity log.\nAll done!\n"
            ),
        })
    }
}
