use serde_json::{Value, json};
use spatie_activitylog::*;
use spatie_laravel_contracts::database::{Column, ColumnType};
use spatie_laravel_standin::database::SqliteDatabase;
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::Arc,
};

fn reference(kind: &str, id: i64) -> ModelRef {
    ModelRef {
        kind: kind.into(),
        id: id.into(),
    }
}
fn database() -> Result<SqliteDatabase> {
    let mut database = SqliteDatabase::memory()?;
    database.migrate(&[&ActivityMigration::default()])?;
    Ok(database)
}

#[test]
fn fluent_logging_scopes_properties_and_independent_builders() -> Result<()> {
    let mut database = database()?;
    let logger = ActivityLog::default().with_clock(|| 12345);
    let subject = reference("article", 8);
    let causer = reference("admin", 17);
    let activity = logger
        .activity(&mut database)
        .on(subject.clone())
        .by(causer.clone())?
        .in_log("security")
        .event("edited")
        .with_property("nested", json!({"ip": "127.0.0.1"}))
        .created_at(9000)
        .log("changed")?
        .unwrap();
    assert_eq!(activity.created_at, Some(9000));
    assert_eq!(activity.updated_at, Some(12345));
    assert_eq!(
        activity.get_property("nested.ip"),
        Some(&json!("127.0.0.1"))
    );
    assert_eq!(activity.get_property("missing"), None);
    logger
        .activity(&mut database)
        .use_log(None)
        .log("anonymous")?;
    logger
        .activity(&mut database)
        .in_log("other")
        .on(reference("other_article", 8))
        .log("other")?;
    logger
        .activity(&mut database)
        .in_log("security")
        .on(subject.clone())
        .by(reference("user", 17))?
        .event("deleted")
        .log("deleted")?;
    let selected = logger.query(
        &database,
        &ActivityQuery::default()
            .in_log(["security", "other"])
            .for_subject(subject)
            .caused_by(causer)
            .for_event("edited"),
    )?;
    assert_eq!(selected, vec![activity]);
    let selected = logger.query(
        &database,
        &ActivityQuery::default()
            .in_log(["security", "other"])
            .offset(1)
            .limit(1),
    )?;
    assert_eq!(selected[0].description, "other");
    let all = logger.query(&database, &ActivityQuery::default())?;
    assert_eq!(all[1].log_name, None);
    assert_eq!(all[1].subject, None);
    assert_eq!(all[1].causer, None);
    Ok(())
}

#[test]
fn causer_resolution_is_lazy_and_anonymous_and_tap_are_preserved() -> Result<()> {
    let mut database = database()?;
    let logger = ActivityLog::new(Config {
        default_auth_driver: Some("api".into()),
        ..Config::default()
    });
    let current = Arc::new(std::sync::atomic::AtomicI64::new(2));
    let user = current.clone();
    logger.resolve_using(Arc::new(move |input, guard| {
        assert_eq!(guard, Some("api"));
        match input {
            Some(Causer::Id(id)) if id == "bad" => Err(Error::NotFound(id.clone())),
            Some(Causer::Id(id)) => Ok(Some(reference("users", id.parse().unwrap()))),
            Some(Causer::Model(model)) => Ok(Some(model.clone())),
            None => Ok(Some(reference(
                "users",
                user.load(std::sync::atomic::Ordering::SeqCst),
            ))),
        }
    }));
    let pending = logger.activity(&mut database);
    current.store(5, std::sync::atomic::Ordering::SeqCst);
    assert_eq!(
        pending.log("lazy")?.unwrap().causer,
        Some(reference("users", 5))
    );
    assert_eq!(
        logger
            .activity(&mut database)
            .by_anonymous()
            .log("anonymous")?
            .unwrap()
            .causer,
        None
    );
    assert_eq!(
        logger
            .activity(&mut database)
            .by(9_i64)?
            .log("id")?
            .unwrap()
            .causer,
        Some(reference("users", 9))
    );
    assert!(logger.activity(&mut database).by("bad").is_err());
    let tapped = logger
        .activity(&mut database)
        .tap(|activity| {
            assert_eq!(activity.causer, Some(reference("users", 5)));
            activity.causer = None;
            Ok(())
        })?
        .log("tap")?
        .unwrap();
    assert_eq!(tapped.causer, None);
    assert_eq!(
        logger.activity(&mut database).log("next")?.unwrap().causer,
        Some(reference("users", 5))
    );
    logger.default_causer(Some(reference("system", 90)));
    assert_eq!(
        logger
            .activity(&mut database)
            .by(2_i64)?
            .log("override")?
            .unwrap()
            .causer,
        Some(reference("system", 90))
    );
    Ok(())
}

#[test]
fn replacing_subjects_and_causers_discards_the_previous_identity_attributes() -> Result<()> {
    let mut database = database()?;
    let logger = ActivityLog::default();
    let activity = logger
        .activity(&mut database)
        .on(reference("articles", 1))
        .subject_attributes(
            json!({"title": "private title"})
                .as_object()
                .unwrap()
                .clone(),
        )
        .on(reference("articles", 2))
        .by(reference("users", 3))?
        .causer_attributes(json!({"name": "private name"}).as_object().unwrap().clone())
        .by(reference("users", 4))?
        .log(":subject.id :subject.title :causer.id :causer.name")?
        .unwrap();
    assert_eq!(activity.description, "2 :subject.title 4 :causer.name");

    let anonymous = logger
        .activity(&mut database)
        .by(reference("users", 3))?
        .causer_attributes(json!({"name": "private name"}).as_object().unwrap().clone())
        .by_anonymous()
        .log(":causer.id :causer.name")?
        .unwrap();
    assert_eq!(anonymous.causer, None);
    assert_eq!(anonymous.description, ":causer.id :causer.name");
    Ok(())
}

#[test]
fn scoped_overrides_restore_on_errors_panics_and_nesting() -> Result<()> {
    let mut database = database()?;
    let logger = ActivityLog::default();
    logger.default_causer(Some(reference("system", 4)));
    let panic = catch_unwind(AssertUnwindSafe(|| {
        logger.with_causer(Some(reference("users", 8)), || {
            logger.without_logging(|| {
                assert!(
                    logger
                        .activity(&mut database)
                        .log("ignored")
                        .unwrap()
                        .is_none()
                );
                logger.without_logging(|| assert!(!logger.is_enabled()));
                panic!("simulate failure");
            });
        })
    }));
    assert!(panic.is_err());
    assert!(logger.is_enabled());
    assert_eq!(logger.resolve_causer(None)?, Some(reference("system", 4)));
    logger.disable_logging();
    logger.without_logging(|| assert!(!logger.is_enabled()));
    assert!(!logger.is_enabled());
    logger.enable_logging();
    assert_eq!(logger.query(&database, &ActivityQuery::default())?.len(), 0);
    Ok(())
}

#[test]
fn placeholders_and_ordered_hooks_are_applied_once() -> Result<()> {
    let mut database = database()?;
    let logger = ActivityLog::default();
    logger.before_logging(Arc::new(|activity| {
        assert_eq!(activity.properties.get("stage"), Some(&json!("subject")));
        activity.properties.insert("stage".into(), json!("first"));
        Ok(())
    }));
    logger.before_logging(Arc::new(|activity| {
        assert_eq!(activity.properties.get("stage"), Some(&json!("first")));
        activity.properties.insert("stage".into(), json!("last"));
        Ok(())
    }));
    let activity = logger.activity(&mut database).on(reference("article", 11))
        .subject_attributes(json!({"title": "Hello"}).as_object().unwrap().clone())
        .with_property("items", json!([{"name":"first"}]))
        .before_activity_logged(Arc::new(|activity| { activity.properties.insert("stage".into(), json!("subject")); Ok(()) }))
        .log(":subject.title (:subject.id), :properties.items.0.name. :missing.value :subject.absent")?.unwrap();
    assert_eq!(
        activity.description,
        "Hello (11), first. :missing.value :subject.absent"
    );
    assert_eq!(activity.properties["stage"], "last");
    logger.clear_before_logging_callbacks();
    logger.activity(&mut database).log("no hooks")?;
    Ok(())
}

#[test]
fn custom_activity_columns_actions_and_cleaning_boundaries() -> Result<()> {
    let mut database = SqliteDatabase::memory()?;
    database.migrate(&[&ActivityMigration {
        table: "audits".into(),
        extra_columns: vec![Column {
            name: "batch_uuid".into(),
            kind: ColumnType::Text,
            nullable: true,
        }],
    }])?;
    struct Redact;
    impl LogActivityAction for Redact {
        fn transform_changes(&self, activity: &mut Activity) -> Result<()> {
            activity.attribute_changes.remove("password");
            activity
                .extra
                .insert("batch_uuid".into(), json!("request-1"));
            Ok(())
        }
    }
    let mut logger = ActivityLog::new(Config {
        table_name: "audits".into(),
        ..Config::default()
    })
    .with_clock(|| 1_000_000);
    logger.log_action = Arc::new(Redact);
    for (time, name) in [
        (913599, "default"),
        (913600, "default"),
        (913601, "default"),
        (900000, "other"),
    ] {
        logger
            .activity(&mut database)
            .in_log(name)
            .created_at(time)
            .with_changes(
                json!({"password":"secret","name":"Freek"})
                    .as_object()
                    .unwrap()
                    .clone(),
            )
            .log("test")?;
    }
    assert_eq!(logger.clean(&mut database, 1, Some("default"))?, 1);
    let remaining = logger.query(&database, &ActivityQuery::default())?;
    assert_eq!(remaining.len(), 3);
    assert_eq!(remaining[0].created_at, Some(913600));
    assert_eq!(remaining[0].extra["batch_uuid"], "request-1");
    assert!(!remaining[0].attribute_changes.contains_key("password"));
    assert!(logger.clean(&mut database, 0, None).is_err());

    let buffered = ActivityLog::new(Config {
        table_name: "audits".into(),
        buffer: BufferConfig { enabled: true },
        ..Config::default()
    });
    buffered
        .activity(&mut database)
        .tap(|activity| {
            activity.extra.insert("batch_uuid".into(), json!("batch-2"));
            Ok(())
        })?
        .log("with custom column")?;
    buffered
        .activity(&mut database)
        .log("without custom column")?;
    assert_eq!(buffered.flush(&mut database)?, 2);
    let rows = buffered.query(&database, &ActivityQuery::default().offset(3))?;
    assert_eq!(rows[0].description, "with custom column");
    assert_eq!(rows[0].extra["batch_uuid"], "batch-2");
    assert_eq!(rows[1].description, "without custom column");
    assert_eq!(rows[1].extra["batch_uuid"], Value::Null);
    assert!(
        logger
            .activity(&mut database)
            .tap(|activity| {
                activity
                    .extra
                    .insert("description".into(), json!("shadowed"));
                Ok(())
            })?
            .log("reserved field")
            .is_err()
    );
    Ok(())
}

#[test]
fn sqlite_persists_across_reopen() -> Result<()> {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("audit.sqlite");
    let logger = ActivityLog::default();
    {
        let mut database = SqliteDatabase::open(&path)?;
        database.migrate(&[&ActivityMigration::default()])?;
        logger
            .activity(&mut database)
            .with_property("null", Value::Null)
            .log("persistent")?;
    }
    let database = SqliteDatabase::open(&path)?;
    let rows = logger.query(&database, &ActivityQuery::default())?;
    assert_eq!(rows[0].description, "persistent");
    assert_eq!(rows[0].properties["null"], Value::Null);
    assert!(
        logger
            .query(
                &database,
                &ActivityQuery::default().in_log(Vec::<String>::new())
            )?
            .is_empty()
    );
    Ok(())
}

#[test]
fn php_shaped_rows_and_independent_table_migrations_preserve_keys_and_timestamps() -> Result<()> {
    let mut database = database()?;
    database.migrate(&[&ActivityMigration {
        table: "second_log".into(),
        extra_columns: vec![],
    }])?;
    database.insert("activity_log", &json!({
        "log_name":"imported", "description":"existing row", "subject_type":"users", "subject_id":"007",
        "causer_type":null, "causer_id":null, "event":null, "attribute_changes":null, "properties":null,
        "created_at":"2000-01-01 00:00:00", "updated_at":null
    }).as_object().unwrap().clone())?;
    let logger = ActivityLog::default();
    let subject = ModelRef {
        kind: "users".into(),
        id: "007".into(),
    };
    let imported = logger.query(&database, &ActivityQuery::default().for_subject(subject))?;
    assert_eq!(imported.len(), 1);
    assert_eq!(imported[0].created_at, Some(946684800));
    assert_eq!(imported[0].updated_at, None);
    assert!(imported[0].properties.is_empty());
    assert!(imported[0].attribute_changes.is_empty());
    assert!(
        logger
            .query(
                &database,
                &ActivityQuery::default().for_subject(reference("users", 7))
            )?
            .is_empty()
    );
    logger
        .activity(&mut database)
        .on(reference("users", 7))
        .created_at(-1)
        .log("written row")?;
    let rows = database.query(
        "activity_log",
        &spatie_laravel_contracts::database::Query::default(),
    )?;
    assert_eq!(rows[1]["subject_type"], "users");
    assert_eq!(rows[1]["subject_id"], 7);
    assert_eq!(rows[1]["created_at"], "1969-12-31 23:59:59");
    assert!(!rows[1].contains_key("subject"));
    assert_eq!(
        logger.query(&database, &ActivityQuery::default())?[1].created_at,
        Some(-1)
    );
    let mut list_row = rows[0].clone();
    list_row.remove("id");
    list_row.insert("properties".into(), json!(["first", {"name":"second"}]));
    list_row.insert("attribute_changes".into(), json!([]));
    database.insert("activity_log", &list_row)?;
    let list_activity = logger
        .query(&database, &ActivityQuery::default())?
        .pop()
        .unwrap();
    assert_eq!(list_activity.get_property("0"), Some(&json!("first")));
    assert_eq!(list_activity.get_property("1.name"), Some(&json!("second")));
    assert!(list_activity.attribute_changes.is_empty());
    Ok(())
}
