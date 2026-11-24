use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use spatie_activitylog::*;
use spatie_laravel_contracts::{
    Config as _, Runtime, ServiceProvider,
    database::{Column, ColumnType, Connections, Key, Table},
    instance,
    orm::{AttributeCast, Authentication, Cast, Relation},
    resolve,
};
use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
use std::{path::Path, sync::Arc};

#[derive(Serialize, Deserialize)]
struct User {
    id: Option<String>,
    name: String,
    deleted_at: Option<i64>,
}
impl Model for User {
    const TABLE: &'static str = "users";
    fn key(&self) -> Option<Key> {
        self.id.clone().map(Key::String)
    }
    fn set_key(&mut self, key: Key) -> Result<()> {
        self.id = Some(key.to_string());
        Ok(())
    }
}

#[derive(Serialize, Deserialize)]
struct Article {
    id: Option<String>,
    title: String,
    author_id: String,
    enabled: Value,
    meta: Value,
    quantity: Value,
    published_at: Value,
    deleted_at: Option<i64>,
}
impl Model for Article {
    const TABLE: &'static str = "articles";
    fn key(&self) -> Option<Key> {
        self.id.clone().map(Key::String)
    }
    fn set_key(&mut self, key: Key) -> Result<()> {
        self.id = Some(key.to_string());
        Ok(())
    }
    fn fillable(&self) -> Vec<String> {
        vec!["title".into(), "enabled".into()]
    }
    fn casts() -> Vec<AttributeCast> {
        vec![
            AttributeCast {
                attribute: "title".into(),
                cast: Cast::Custom(Arc::new(|value| {
                    Ok(json!(
                        value
                            .as_str()
                            .ok_or_else(|| Error::Invalid("title".into()))?
                            .trim()
                    ))
                })),
            },
            AttributeCast {
                attribute: "enabled".into(),
                cast: Cast::Boolean,
            },
            AttributeCast {
                attribute: "meta".into(),
                cast: Cast::Json,
            },
            AttributeCast {
                attribute: "quantity".into(),
                cast: Cast::Integer,
            },
            AttributeCast {
                attribute: "quantity".into(),
                cast: Cast::Enum(vec![json!(4), json!(5)]),
            },
            AttributeCast {
                attribute: "published_at".into(),
                cast: Cast::DateTime(Some("%Y-%m-%d".into())),
            },
        ]
    }
    fn relations() -> Vec<Relation> {
        vec![Relation::belongs_to("author", "users", "author_id")]
    }
}
impl ActivityModel for Article {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
            .log_fillable()
            .log_only(["author.name", "meta->version", "published_at", "quantity"])
            .use_attribute_raw_values(["quantity"])
            .log_only_dirty()
            .set_description_for_event(|event| format!(":causer.name {event} :subject.title"))
    }
    fn events_to_be_recorded(&self) -> Vec<String> {
        [
            "created",
            "updated",
            "deleted",
            "restored",
            "retrieved",
            "reviewed",
        ]
        .map(str::to_owned)
        .into()
    }
    fn before_activity_logged(&self, activity: &mut Activity, _: &str) -> Result<()> {
        assert!(!activity.properties.contains_key("model_hook"));
        activity.properties.insert("model_hook".into(), json!(true));
        Ok(())
    }
}

struct ModelsProvider;
impl ServiceProvider for ModelsProvider {
    fn register(&self, _: &mut dyn Runtime) -> Result<()> {
        Ok(())
    }
    fn boot(&self, runtime: &mut dyn Runtime) -> Result<()> {
        runtime.models_mut().register::<User>("users")?;
        ActivitylogServiceProvider::observe::<Article>(runtime, "article")
    }
}

fn database(path: &Path) -> Result<SqliteDatabase> {
    let mut database = SqliteDatabase::open(path)?;
    database.migrate(&[&ActivityMigration::default()])?;
    for (name, columns) in [
        (
            "users",
            vec![
                ("name", ColumnType::Text, false),
                ("deleted_at", ColumnType::Integer, true),
            ],
        ),
        (
            "articles",
            vec![
                ("title", ColumnType::Text, false),
                ("author_id", ColumnType::Text, false),
                ("enabled", ColumnType::Json, false),
                ("meta", ColumnType::Text, false),
                ("quantity", ColumnType::Text, false),
                ("published_at", ColumnType::Json, false),
                ("deleted_at", ColumnType::Integer, true),
            ],
        ),
    ] {
        database.create_keyed_table(
            &Table {
                name: name.into(),
                columns: columns
                    .into_iter()
                    .map(|(name, kind, nullable)| Column {
                        name: name.into(),
                        kind,
                        nullable,
                    })
                    .collect(),
                unique: vec![],
            },
            true,
        )?;
    }
    database.insert_keyed(
        "users",
        Some(&"01J-USER".into()),
        &json!({"name":"Freek", "deleted_at":null})
            .as_object()
            .unwrap()
            .clone(),
    )?;
    Ok(database)
}

fn article(id: &str) -> Article {
    Article {
        id: Some(id.into()),
        title: " Original ".into(),
        author_id: "01J-USER".into(),
        enabled: json!(1),
        meta: json!(r#"{"version":1,"ignored":true}"#),
        quantity: json!("0004"),
        published_at: json!(0),
        deleted_at: None,
    }
}

fn app(path: &Path, buffered: bool, separate: bool) -> Result<Application> {
    let mut config = JsonConfig::default();
    config.set("activitylog.buffer.enabled", json!(buffered))?;
    config.set("auth.defaults.guard", json!("api"))?;
    config.set("auth.guards.api.model", json!("users"))?;
    if separate {
        config.set("activitylog.database_connection", json!("audit"))?;
    }
    let mut app = Application::boot(config, &[&ActivitylogServiceProvider, &ModelsProvider])?;
    let path = path.to_path_buf();
    let factory: spatie_laravel_contracts::database::ConnectionFactory =
        Arc::new(move || Ok(Box::new(SqliteDatabase::open(&path)?)));
    if separate {
        resolve::<Connections>(app.container())?.register("audit", factory)?;
    } else {
        instance(app.container_mut(), DatabaseFactory(factory))?;
    }
    Ok(app)
}

#[test]
fn framework_models_observe_uuid_keys_casts_relations_auth_and_all_lifecycle_events() -> Result<()>
{
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("app.sqlite");
    let mut database = database(&path)?;
    let mut app = app(&path, true, false)?;
    let key = "550e8400-e29b-41d4-a716-446655440000";
    app.scope(|runtime| {
        resolve::<Authentication>(runtime.container())?.login("api", "users", "01J-USER");
        let logger = resolve::<ActivityLog>(runtime.container())?;
        logger.before_logging(Arc::new(|activity| {
            assert_eq!(activity.properties["model_hook"], true);
            Ok(())
        }));
        let mut model = article(key);
        let mut models = runtime.models::<Article>(&mut database);
        models.save(&mut model)?;
        assert_eq!(model.raw_attributes()?["title"], " Original ");
        assert_eq!(model.attributes()?["title"], "Original");
        model.title = "Edited".into();
        model.enabled = json!(0);
        model.quantity = json!("0005");
        models.save(&mut model)?;
        assert!(models.find(key)?.is_some());
        models.soft_delete(&mut model, 100)?;
        models.restore(&mut model)?;
        models.record_event(&model, "reviewed")?;
        models.delete(&model)?;
        assert_eq!(logger.pending_count(), 7);
        assert!(
            logger
                .query(&database, &ActivityQuery::default())?
                .is_empty()
        );
        Ok(())
    })?;
    let logger = resolve::<ActivityLog>(app.container())?;
    assert_eq!(logger.pending_count(), 0);
    let rows = logger.query(&database, &ActivityQuery::default())?;
    assert_eq!(rows.len(), 7);
    assert_eq!(rows[0].subject.as_ref().unwrap().id, Key::from(key));
    assert_eq!(rows[0].subject.as_ref().unwrap().kind, "article");
    assert_eq!(rows[0].causer.as_ref().unwrap().id, Key::from("01J-USER"));
    assert_eq!(rows[0].description, "Freek created Original");
    assert_eq!(
        rows[0].attribute_changes["attributes"],
        json!({
            "title":"Original", "enabled":true, "author.name":"Freek", "meta":{"version":1},
            "quantity":"0004", "published_at":"1970-01-01"
        })
    );
    assert_eq!(
        rows[1].attribute_changes,
        json!({
            "old":{"title":"Original", "enabled":true, "quantity":"0004"},
            "attributes":{"title":"Edited", "enabled":false, "quantity":"0005"}
        })
        .as_object()
        .unwrap()
        .clone()
    );
    assert_eq!(
        logger.causer_from_database(&database, &rows[0])?.unwrap()["name"],
        "Freek"
    );
    assert!(logger.subject_from_database(&database, &rows[0])?.is_none());
    assert_eq!(
        rows.iter()
            .map(|row| row.event.as_deref().unwrap())
            .collect::<Vec<_>>(),
        [
            "created",
            "updated",
            "retrieved",
            "deleted",
            "restored",
            "reviewed",
            "deleted"
        ]
    );
    assert!(
        resolve::<Authentication>(app.container())?
            .user("api", None)
            .is_none()
    );
    Ok(())
}

#[test]
fn termination_flushes_on_errors_and_panics_and_retains_failed_flushes_for_retry() -> Result<()> {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("app.sqlite");
    let mut database = database(&path)?;
    let mut app = app(&path, true, false)?;
    assert!(
        app.scope::<()>(|runtime| {
            runtime
                .models::<Article>(&mut database)
                .save(&mut article("error-key"))?;
            Err(Error::Backend("failed request".into()))
        })
        .is_err()
    );
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            app.scope::<()>(|runtime| {
                runtime
                    .models::<Article>(&mut database)
                    .save(&mut article("panic-key"))?;
                panic!("failed job");
            })
        }))
        .is_err()
    );
    let logger = resolve::<ActivityLog>(app.container())?;
    assert_eq!(logger.query(&database, &ActivityQuery::default())?.len(), 2);
    let mut failure_config = JsonConfig::default();
    failure_config.set("activitylog.buffer.enabled", json!(true))?;
    failure_config.set("activitylog.database_connection", json!("broken"))?;
    let mut failing = Application::boot(failure_config, &[&ActivitylogServiceProvider])?;
    let bad = folder.path().join("repair.sqlite");
    let repair = bad.clone();
    resolve::<Connections>(failing.container())?.register(
        "broken",
        Arc::new(move || Ok(Box::new(SqliteDatabase::open(&bad)?))),
    )?;
    assert!(
        failing
            .scope(|runtime| {
                resolve::<ActivityLog>(runtime.container())?
                    .activity(&mut database)
                    .log("retry")?;
                Ok(())
            })
            .is_err()
    );
    assert_eq!(
        resolve::<ActivityLog>(failing.container())?.pending_count(),
        1
    );
    SqliteDatabase::open(&repair)?.migrate(&[&ActivityMigration::default()])?;
    failing.scope(|_| Ok(()))?;
    assert_eq!(
        ActivityLog::default().query(&SqliteDatabase::open(&repair)?, &ActivityQuery::default())?
            [0]
        .description,
        "retry"
    );
    Ok(())
}

#[test]
fn configured_audit_connection_observes_only_committed_models_in_both_buffer_modes() -> Result<()> {
    for buffered in [false, true] {
        let folder = tempfile::tempdir().unwrap();
        let source_path = folder.path().join("source.sqlite");
        let audit_path = folder.path().join("audit.sqlite");
        let mut source = database(&source_path)?;
        let mut audit = SqliteDatabase::open(&audit_path)?;
        audit.migrate(&[&ActivityMigration::default()])?;
        let mut app = app(&audit_path, buffered, true)?;
        app.scope(|runtime| {
            assert!(
                source
                    .transaction(&mut |source| {
                        runtime
                            .models::<Article>(source)
                            .save(&mut article("rolled-back"))?;
                        Err(Error::Backend("rollback".into()))
                    })
                    .is_err()
            );
            source.transaction(&mut |source| {
                runtime
                    .models::<Article>(source)
                    .save(&mut article("committed"))?;
                assert!(
                    ActivityLog::default()
                        .query(&audit, &ActivityQuery::default())?
                        .is_empty()
                );
                Ok(())
            })?;
            resolve::<ActivityLog>(runtime.container())?
                .activity(&mut source)
                .log("manual audit")?;
            Ok(())
        })?;
        let rows = ActivityLog::default().query(&audit, &ActivityQuery::default())?;
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].subject.as_ref().unwrap().id, Key::from("committed"));
        assert_eq!(rows[1].description, "manual audit");
        assert!(
            ActivityLog::default()
                .query(&source, &ActivityQuery::default())?
                .is_empty()
        );
    }
    Ok(())
}

#[test]
fn manual_logging_uses_registered_auth_and_metadata_and_accepts_unsaved_models() -> Result<()> {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("app.sqlite");
    let mut database = database(&path)?;
    let mut app = app(&path, false, false)?;
    app.scope(|runtime| {
        let logger = resolve::<ActivityLog>(runtime.container())?;
        let mut model = article("unused");
        model.id = None;
        let user = User {
            id: None,
            name: "Guest".into(),
            deleted_at: None,
        };
        let entry = logger
            .activity(&mut database)
            .performed_on_model(&model)?
            .caused_by_model(&user)?
            .log(":causer.name edited :subject.title")?
            .unwrap();
        assert_eq!(entry.description, "Guest edited Original");
        assert_eq!(entry.subject.as_ref().unwrap().id, Key::Null);
        assert_eq!(entry.subject.as_ref().unwrap().kind, "article");
        assert_eq!(entry.causer.as_ref().unwrap().id, Key::Null);
        assert_eq!(entry.properties["model_hook"], true);
        let replacement = logger
            .activity(&mut database)
            .performed_on_model(&model)?
            .performed_on(ModelRef {
                kind: "other".into(),
                id: 2.into(),
            })
            .log(":subject.title")?
            .unwrap();
        assert_eq!(replacement.description, ":subject.title");
        assert!(!replacement.properties.contains_key("model_hook"));
        let overridden = logger
            .with_causer(
                Some(ModelRef {
                    kind: "users".into(),
                    id: "01J-USER".into(),
                }),
                || {
                    logger
                        .activity(&mut database)
                        .caused_by_model(&user)?
                        .log(":causer.name")
                },
            )?
            .unwrap();
        assert_eq!(overridden.description, "Freek");
        let entry = logger
            .activity(&mut database)
            .by("01J-USER")?
            .log(":causer.name")?
            .unwrap();
        assert_eq!(entry.description, "Freek");
        assert!(logger.activity(&mut database).by("missing").is_err());
        database.update_keyed(
            "users",
            &"01J-USER".into(),
            &json!({"deleted_at":1}).as_object().unwrap().clone(),
        )?;
        assert!(logger.causer_from_database(&database, &entry)?.is_none());
        runtime
            .models::<Article>(&mut database)
            .save(&mut article("hidden-author"))?;
        let hidden_author = logger.query(
            &database,
            &ActivityQuery::default().for_subject(ModelRef {
                kind: "article".into(),
                id: "hidden-author".into(),
            }),
        )?;
        assert_eq!(
            hidden_author[0].attribute_changes["attributes"]["author.name"],
            Value::Null
        );
        let subject = Activity {
            subject: entry.causer.clone(),
            ..entry
        };
        assert!(logger.subject_from_database(&database, &subject)?.is_none());
        let including_deleted = ActivityLog::new(Config {
            include_soft_deleted_subjects: true,
            ..Config::default()
        })
        .with_registry(resolve(runtime.container())?);
        assert_eq!(
            including_deleted
                .subject_from_database(&database, &subject)?
                .unwrap()["name"],
            "Freek"
        );
        Ok(())
    })
}

#[test]
fn integer_auth_late_registration_and_cast_failures_preserve_identity_and_values() -> Result<()> {
    #[derive(Serialize, Deserialize)]
    struct Actor {
        id: Option<i64>,
        name: String,
        score: Value,
        joined_at: Value,
    }
    impl Model for Actor {
        const TABLE: &'static str = "actors";
        fn id(&self) -> Option<i64> {
            self.id
        }
        fn set_id(&mut self, id: i64) {
            self.id = Some(id);
        }
        fn casts() -> Vec<AttributeCast> {
            vec![
                AttributeCast {
                    attribute: "score".into(),
                    cast: Cast::Float,
                },
                AttributeCast {
                    attribute: "joined_at".into(),
                    cast: Cast::DateTime(None),
                },
            ]
        }
    }
    let mut database = SqliteDatabase::memory()?;
    database.migrate(&[&ActivityMigration::default()])?;
    database.create_table(&Table {
        name: "actors".into(),
        columns: ["name", "score", "joined_at"]
            .map(|name| Column {
                name: name.into(),
                kind: ColumnType::Text,
                nullable: false,
            })
            .into(),
        unique: vec![],
    })?;
    let mut config = JsonConfig::default();
    config.set("auth.guards.web.model", json!("actor"))?;
    let mut app = Application::boot(config, &[&ActivitylogServiceProvider])?;
    let logger = resolve::<ActivityLog>(app.container())?;
    // Register after the logger already holds a registry handle.
    app.models_mut().register::<Actor>("actor")?;
    let mut actor = Actor {
        id: None,
        name: "Editor".into(),
        score: json!("1.25"),
        joined_at: json!("2020-01-01T00:15:00+01:00"),
    };
    app.models::<Actor>(&mut database).save(&mut actor)?;
    resolve::<Authentication>(app.container())?.login("web", "actor", actor.id.unwrap());
    app.scope(|_| {
        for id in [None, Some(1)] {
            let pending = logger.activity(&mut database);
            let pending = if let Some(id) = id {
                pending.by(id)?
            } else {
                pending
            };
            let activity = pending
                .log(":causer.name :causer.score :causer.joined_at")?
                .unwrap();
            assert_eq!(activity.causer.as_ref().unwrap().id, Key::Integer(1));
            assert_eq!(activity.description, "Editor 1.25 2019-12-31T23:15:00Z");
        }
        Ok(())
    })?;
    actor.score = json!("NaN");
    assert!(actor.attributes().is_err());
    actor.score = json!("1.25");
    actor.joined_at = json!("not a date");
    assert!(actor.attributes().is_err());
    let mut model = article("date-edge");
    model.published_at = json!("2020-01-01T00:15:00+01:00");
    assert_eq!(model.attributes()?["published_at"], "2019-12-31");
    model.quantity = json!("9");
    assert!(model.attributes().is_err());
    Ok(())
}
