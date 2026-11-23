use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use spatie_activitylog::*;
use spatie_laravel_contracts::database::{Column, ColumnType, Table};
use spatie_laravel_standin::database::SqliteDatabase;
use std::sync::Arc;

#[derive(Serialize, Deserialize)]
struct Article {
    id: Option<i64>,
    name: String,
    other: String,
    secret: String,
    meta: Value,
    deleted_at: Option<i64>,
    #[serde(skip)]
    options: LogOptions,
}
impl Model for Article {
    const TABLE: &'static str = "articles";
    fn id(&self) -> Option<i64> {
        self.id
    }
    fn set_id(&mut self, id: i64) {
        self.id = Some(id);
    }
}
impl ActivityModel for Article {
    fn get_activitylog_options(&self) -> LogOptions {
        self.options.clone()
    }
    fn morph_class(&self) -> &str {
        "article"
    }
    fn activity_snapshot(&self) -> Result<ModelSnapshot> {
        let raw = serde_json::to_value(self)?.as_object().unwrap().clone();
        let mut casted = raw.clone();
        casted.insert("name".into(), json!(self.name.to_uppercase()));
        casted.insert("author".into(), json!({"name":"Freek"}));
        Ok(ModelSnapshot {
            reference: ModelRef {
                kind: "article".into(),
                id: self.id.unwrap().into(),
            },
            raw_attributes: raw,
            attributes: casted,
            fillable: vec!["name".into(), "secret".into()],
            guarded: vec!["secret".into()],
        })
    }
    fn before_activity_logged(&self, activity: &mut Activity, event: &str) -> Result<()> {
        assert!(!activity.properties.contains_key("subject_hook"));
        activity
            .properties
            .insert("subject_hook".into(), json!(event));
        Ok(())
    }
}

fn article() -> Article {
    Article {
        id: None,
        name: "first".into(),
        other: "second".into(),
        secret: "hidden".into(),
        meta: json!({"tracked":{"value":1},"ignored":true}),
        deleted_at: None,
        options: LogOptions::defaults()
            .log_only(["name", "other"])
            .log_only_dirty(),
    }
}
fn database() -> Result<SqliteDatabase> {
    let mut database = SqliteDatabase::memory()?;
    database.migrate(&[&ActivityMigration::default()])?;
    database.create_table(&Table {
        name: "articles".into(),
        columns: [
            ("name", ColumnType::Text, false),
            ("other", ColumnType::Text, false),
            ("secret", ColumnType::Text, false),
            ("meta", ColumnType::Json, true),
            ("deleted_at", ColumnType::Integer, true),
        ]
        .into_iter()
        .map(|(name, kind, nullable)| Column {
            name: name.into(),
            kind,
            nullable,
        })
        .collect(),
        unique: Vec::new(),
    })?;
    Ok(database)
}

#[test]
fn create_swapped_update_delete_and_relationship_scopes() -> Result<()> {
    let mut database = database()?;
    struct CountTransforms;
    impl LogActivityAction for CountTransforms {
        fn transform_changes(&self, activity: &mut Activity) -> Result<()> {
            let count = activity
                .properties
                .get("transforms")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            activity
                .properties
                .insert("transforms".into(), json!(count + 1));
            Ok(())
        }
    }
    let mut logger = ActivityLog::default();
    logger.log_action = Arc::new(CountTransforms);
    logger.before_logging(Arc::new(|activity| {
        assert_eq!(activity.properties["transforms"], 1);
        assert_eq!(
            activity.properties.get("subject_hook"),
            activity.event.as_ref().map(|value| json!(value)).as_ref()
        );
        Ok(())
    }));
    let mut article = article();
    let mut models = LoggedModels::new(&mut database, &logger);
    let created = models.save(&mut article)?.unwrap();
    assert_eq!(
        created.attribute_changes,
        json!({"attributes":{"name":"FIRST","other":"second"}})
            .as_object()
            .unwrap()
            .clone()
    );
    article.name = "second".into();
    article.other = "first".into();
    let updated = models.save(&mut article)?.unwrap();
    assert_eq!(updated.attribute_changes, json!({"attributes":{"name":"SECOND","other":"first"},"old":{"name":"FIRST","other":"second"}}).as_object().unwrap().clone());
    assert!(models.save(&mut article)?.is_none());
    assert_eq!(models.activities_as_subject(&article)?.len(), 2);
    assert_eq!(models.activities_as_causer(&article)?.len(), 0);
    let deleted = models.delete(&article)?.unwrap();
    assert_eq!(
        deleted.attribute_changes,
        json!({"old":{"name":"SECOND","other":"first"}})
            .as_object()
            .unwrap()
            .clone()
    );
    assert!(models.find(article.id.unwrap())?.is_none());
    Ok(())
}

#[test]
fn options_union_exclusions_raw_related_and_nested_json() -> Result<()> {
    let mut database = database()?;
    let logger = ActivityLog::new(Config {
        default_except_attributes: vec!["secret".into(), "deleted_at".into()],
        ..Config::default()
    });
    let mut article = article();
    article.options = LogOptions::defaults()
        .log_fillable()
        .log_unguarded()
        .log_only(["author.name", "meta->tracked->value", "meta->missing"])
        .log_except(["id", "other", "meta", "author"])
        .use_attribute_raw_values(["name"]);
    let activity = LoggedModels::new(&mut database, &logger)
        .save(&mut article)?
        .unwrap();
    assert_eq!(activity.attribute_changes, json!({"attributes":{"name":"first","author.name":"Freek","meta":{"tracked":{"value":1},"missing":null}}}).as_object().unwrap().clone());
    let serialized = serde_json::to_string(&article.options)?;
    let options: LogOptions = serde_json::from_str(&serialized)?;
    assert!(options.log_fillable);
    assert_eq!(options.attribute_raw_values, ["name"]);
    Ok(())
}

#[test]
fn untracked_json_ignored_fields_empty_logs_and_descriptions() -> Result<()> {
    let mut database = database()?;
    let logger = ActivityLog::default();
    let mut article = article();
    article.options = LogOptions::defaults()
        .log_only(["meta->tracked->value"])
        .log_only_dirty()
        .dont_log_empty_changes()
        .dont_log_if_attributes_changed_only(["other"])
        .use_log_name("articles")
        .set_description_for_event(|event| format!("article {event}"));
    let mut models = LoggedModels::new(&mut database, &logger);
    assert_eq!(
        models.save(&mut article)?.unwrap().description,
        "article created"
    );
    article.other = "ignored".into();
    assert!(models.save(&mut article)?.is_none());
    article.meta["ignored"] = json!(false);
    assert!(models.save(&mut article)?.is_none());
    article.meta["tracked"]["value"] = json!(2);
    let activity = models.save(&mut article)?.unwrap();
    assert_eq!(activity.log_name.as_deref(), Some("articles"));
    assert_eq!(activity.attribute_changes, json!({"attributes":{"meta":{"tracked":{"value":2}}},"old":{"meta":{"tracked":{"value":1}}}}).as_object().unwrap().clone());
    article.options = LogOptions::defaults().set_description_for_event(|_| String::new());
    assert!(serde_json::to_string(&article.options).is_err());
    article.name = "no description".into();
    assert!(models.save(&mut article)?.is_none());
    Ok(())
}

#[test]
fn soft_delete_restore_repository_toggle_and_default_empty_changes() -> Result<()> {
    let mut database = database()?;
    let logger = ActivityLog::default().with_clock(|| 50);
    let mut article = article();
    article.options = LogOptions::defaults();
    let mut models = LoggedModels::new(&mut database, &logger);
    assert!(
        models
            .save(&mut article)?
            .unwrap()
            .attribute_changes
            .is_empty()
    );
    models.disable_logging();
    article.name = "not logged".into();
    assert!(models.save(&mut article)?.is_none());
    models.enable_logging();
    assert_eq!(
        models.soft_delete(&mut article)?.unwrap().event.as_deref(),
        Some("deleted")
    );
    assert_eq!(article.deleted_at, Some(50));
    assert_eq!(
        models.restore(&mut article)?.unwrap().event.as_deref(),
        Some("restored")
    );
    assert_eq!(article.deleted_at, None);
    assert_eq!(models.activities_as_subject(&article)?.len(), 3);
    Ok(())
}

#[test]
fn null_and_false_differ_and_model_writes_roll_back_with_activities() -> Result<()> {
    for buffered in [false, true] {
        let mut database = database()?;
        let logger = ActivityLog::new(Config {
            buffer: BufferConfig { enabled: buffered },
            ..Config::default()
        });
        let mut article = article();
        article.options = LogOptions::defaults().log_only(["meta"]).log_only_dirty();
        article.meta = json!(false);
        LoggedModels::new(&mut database, &logger).save(&mut article)?;
        logger.flush(&mut database)?;
        let result = database.transaction(&mut |database| {
            article.meta = Value::Null;
            let activity = LoggedModels::new(database, &logger)
                .save(&mut article)?
                .unwrap();
            assert_eq!(
                activity.attribute_changes,
                json!({"attributes":{"meta":null},"old":{"meta":false}})
                    .as_object()
                    .unwrap()
                    .clone()
            );
            Err(Error::Backend("rollback".into()))
        });
        assert!(result.is_err());
        logger.flush(&mut database)?;
        assert_eq!(logger.query(&database, &ActivityQuery::default())?.len(), 1);
        assert_eq!(
            LoggedModels::<Article>::new(&mut database, &logger)
                .find(article.id.unwrap())?
                .unwrap()
                .meta,
            json!(false)
        );
    }
    Ok(())
}

#[test]
fn automatic_model_logs_on_a_separate_connection_wait_for_subject_commit() -> Result<()> {
    use std::{cell::RefCell, rc::Rc};
    for buffered in [false, true] {
        let mut source = database()?;
        let audit = Rc::new(RefCell::new(database()?));
        let logger = ActivityLog::new(Config {
            buffer: BufferConfig { enabled: buffered },
            ..Config::default()
        });
        let target = audit.clone();
        let target_logger = logger.clone();
        let sink: ActivitySink = Rc::new(move |activity| {
            target_logger
                .activity(&mut *target.borrow_mut())
                .save_prepared(activity)
        });
        for commit in [false, true] {
            let result = source.transaction(&mut |source| {
                let mut article = article();
                let activity = LoggedModels::new(source, &logger)
                    .with_activity_sink(sink.clone())
                    .save(&mut article)?
                    .unwrap();
                assert!(activity.id.is_none());
                assert!(
                    logger
                        .query(&*audit.borrow(), &ActivityQuery::default())?
                        .is_empty()
                );
                if commit {
                    Ok(())
                } else {
                    Err(Error::Backend("rollback".into()))
                }
            });
            assert_eq!(result.is_ok(), commit);
        }
        logger.flush(&mut *audit.borrow_mut())?;
        let rows = logger.query(&*audit.borrow(), &ActivityQuery::default())?;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].event.as_deref(), Some("created"));
        assert_eq!(rows[0].attribute_changes["attributes"]["name"], "FIRST");
    }
    Ok(())
}

#[test]
fn id_only_models_log_creation_and_opted_in_retrieval() -> Result<()> {
    #[derive(Serialize, Deserialize)]
    struct Note {
        id: Option<i64>,
    }
    impl Model for Note {
        const TABLE: &'static str = "notes";
        fn id(&self) -> Option<i64> {
            self.id
        }
        fn set_id(&mut self, id: i64) {
            self.id = Some(id);
        }
    }
    impl ActivityModel for Note {
        fn events_to_be_recorded(&self) -> Vec<String> {
            vec!["created".into(), "retrieved".into()]
        }
    }
    let mut database = database()?;
    database.create_table(&Table {
        name: "notes".into(),
        columns: vec![],
        unique: vec![],
    })?;
    let logger = ActivityLog::default();
    let mut models = LoggedModels::new(&mut database, &logger);
    let mut note = Note { id: None };
    assert_eq!(
        models.save(&mut note)?.unwrap().event.as_deref(),
        Some("created")
    );
    assert!(models.find(note.id.unwrap())?.is_some());
    let rows = models.activities_as_subject(&note)?;
    assert_eq!(
        rows.iter()
            .map(|activity| activity.event.as_deref().unwrap())
            .collect::<Vec<_>>(),
        ["created", "retrieved"]
    );
    Ok(())
}
