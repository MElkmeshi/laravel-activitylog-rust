use serde_json::json;
use spatie_activitylog::*;
use spatie_laravel_contracts::{Config as ConfigContract, Runtime, instance, resolve};
use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
use std::sync::Arc;

#[test]
fn provider_respects_configuration_and_resets_request_state() -> Result<()> {
    let mut config = JsonConfig::default();
    config.set("activitylog.enabled", json!(false))?;
    config.set("activitylog.default_log_name", json!(null))?;
    let mut app = Application::boot(config, &[&ActivitylogServiceProvider])?;
    let logger = resolve::<ActivityLog>(app.container())?;
    assert!(!logger.is_enabled());
    assert_eq!(logger.config.default_log_name, None);
    assert_eq!(logger.config.clean_after_days, 365);
    logger.enable_logging();
    logger.default_causer(Some(ModelRef {
        kind: "users".into(),
        id: 3.into(),
    }));
    logger.before_logging(Arc::new(|_| Err(Error::Backend("old scope".into()))));
    app.container_mut().reset_scope();
    let next = resolve::<ActivityLog>(app.container())?;
    assert!(!next.is_enabled());
    assert_eq!(next.resolve_causer(None)?, None);
    next.enable_logging();
    let mut database = SqliteDatabase::memory()?;
    database.migrate(&[&ActivityMigration::default()])?;
    assert!(next.activity(&mut database).log("new scope")?.is_some());
    assert!(!Arc::ptr_eq(&logger, &next));
    let mut config = JsonConfig::default();
    config.set("activitylog.enabled", json!(null))?;
    config.set("activitylog.buffer", json!({}))?;
    let app = Application::boot(config, &[&ActivitylogServiceProvider])?;
    assert!(resolve::<ActivityLog>(app.container())?.is_enabled());
    Ok(())
}

#[test]
fn clean_command_validates_days_protects_production_and_uses_selected_connection() -> Result<()> {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("activities.sqlite");
    let mut database = SqliteDatabase::open(&path)?;
    database.migrate(&[&ActivityMigration::default()])?;
    let logger = ActivityLog::default();
    logger
        .activity(&mut database)
        .in_log("target")
        .created_at(1)
        .log("old")?;
    logger
        .activity(&mut database)
        .in_log("other")
        .created_at(1)
        .log("keep")?;
    logger
        .activity(&mut database)
        .in_log("target")
        .log("recent")?;
    let mut config = JsonConfig::default();
    config.set("app.env", json!("production"))?;
    let mut app = Application::boot(config, &[&ActivitylogServiceProvider])?;
    instance(
        app.container_mut(),
        DatabaseFactory(Arc::new(move || Ok(Box::new(SqliteDatabase::open(&path)?)))),
    )?;
    for args in [
        vec!["--days=0"],
        vec!["--days=-1"],
        vec!["--days=abc"],
        vec!["--days"],
        vec!["--days=4294967296"],
        vec!["target"],
    ] {
        assert_eq!(
            app.run(
                "activitylog:clean",
                &args.into_iter().map(str::to_owned).collect::<Vec<_>>()
            )?
            .exit_code,
            1
        );
    }
    assert_eq!(logger.query(&database, &ActivityQuery::default())?.len(), 3);
    let result = app.run(
        "activitylog:clean",
        &[
            "target".into(),
            "--days".into(),
            "1".into(),
            "--force".into(),
        ],
    )?;
    assert_eq!(result.exit_code, 0);
    assert!(result.stdout.contains("Deleted 1 record(s)"));
    let rows = logger.query(&database, &ActivityQuery::default())?;
    assert_eq!(
        rows.iter()
            .map(|activity| activity.description.as_str())
            .collect::<Vec<_>>(),
        ["keep", "recent"]
    );
    assert!(app.run("activitylog:clean", &["--unknown".into()]).is_err());
    Ok(())
}

#[test]
fn subject_resolver_receives_soft_delete_policy_and_causer_does_not() -> Result<()> {
    struct Resolver;
    impl SubjectResolver for Resolver {
        fn resolve(
            &self,
            reference: &ModelRef,
            include_soft_deleted: bool,
        ) -> Result<Option<Attributes>> {
            if reference.kind == "deleted" && !include_soft_deleted {
                return Ok(None);
            }
            Ok(Some(
                json!({"id":reference.id,"name":"Freek"})
                    .as_object()
                    .unwrap()
                    .clone(),
            ))
        }
    }
    let mut activity = Activity::new(Some("default".into()), 0);
    activity.subject = Some(ModelRef {
        kind: "deleted".into(),
        id: 8.into(),
    });
    activity.causer = activity.subject.clone();
    assert_eq!(ActivityLog::default().subject(&activity, &Resolver)?, None);
    let logger = ActivityLog::new(Config {
        include_soft_deleted_subjects: true,
        ..Config::default()
    });
    assert_eq!(logger.subject(&activity, &Resolver)?.unwrap()["id"], 8);
    assert_eq!(activity.causer(&Resolver)?, None);
    Ok(())
}
