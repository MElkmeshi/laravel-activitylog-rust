# Documentation examples

These fixtures run with `cargo test --doc`. Each visible example must match its source page exactly; `scripts/check-docs.py` checks this. Lines starting with `# ` contain test setup and assertions, not reader-facing example code.

## README.md:1

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
let logger = ActivityLog::default();
logger.activity(&mut database).log("Look mum, I logged something")?;
# Ok(())
# }
```

## README.md:2

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let activities = logger.query(&database, &ActivityQuery::default())?;
# assert!(activities.is_empty());
# Ok(())
# }
```

## README.md:3

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, ModelRef, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
# let an_eloquent_model = ModelRef { kind: "article".into(), id: 42.into() };
# let user = ModelRef { kind: "user".into(), id: 7.into() };
logger.activity(&mut database)
    .performed_on(an_eloquent_model.clone())
    .caused_by(user.clone())?
    .with_properties(serde_json::json!({"customProperty": "customValue"}).as_object().unwrap().clone())
    .log("Look, I logged something")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let last_logged_activity = activities.last().unwrap();

assert_eq!(last_logged_activity.subject, Some(an_eloquent_model));
assert_eq!(last_logged_activity.causer, Some(user));
assert_eq!(last_logged_activity.get_property("customProperty"), Some(&serde_json::json!("customValue")));
assert_eq!(last_logged_activity.description, "Look, I logged something");
# Ok(())
# }
```

## README.md:4

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityModel, ActivityQuery, ActivitylogServiceProvider, Database, LogOptions, Model, Result};
# use spatie_laravel_contracts::{Runtime, ServiceProvider, resolve, database::{Column, ColumnType, Table}};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
# impl ActivityModel for NewsItem {
#     fn get_activitylog_options(&self) -> LogOptions { LogOptions::defaults().log_only(["name", "text"]) }
# }
# struct AppServiceProvider;
# impl ServiceProvider for AppServiceProvider {
#     fn register(&self, runtime: &mut dyn Runtime) -> Result<()> { ActivitylogServiceProvider::observe::<NewsItem>(runtime, "news_item") }
# }
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# database.create_table(&Table { name: "news_items".into(), columns: ["name", "text"].into_iter().map(|name| Column { name: name.into(), kind: ColumnType::Text, nullable: false }).collect(), unique: vec![] })?;
# let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider, &AppServiceProvider])?;
# let logger = resolve::<ActivityLog>(app.container())?;
# let mut news_item = NewsItem { id: None, name: "original name".into(), text: "Lorem".into() };
# app.models::<NewsItem>(&mut database).save(&mut news_item)?;
news_item.name = "updated name".into();
app.models::<NewsItem>(&mut database).save(&mut news_item)?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let activity = activities.last().unwrap();

assert_eq!(activity.description, "updated");
assert_eq!(activity.subject.as_ref().unwrap().id, news_item.id.unwrap().into());
# assert_eq!(activity.attribute_changes, serde_json::json!({"attributes": {"name": "updated name", "text": "Lorem"}, "old": {"name": "original name", "text": "Lorem"}}).as_object().unwrap().clone());
# Ok(())
# }
```

## docs/advanced-usage/before-logging-hook.md:1

```rust
use std::sync::Arc;
# use spatie_activitylog::ActivityLog;
# let logger = ActivityLog::default();

logger.before_logging(Arc::new(|activity| {
    activity.properties.insert("ip".into(), "127.0.0.1".into());
    Ok(())
}));
```

## docs/advanced-usage/before-logging-hook.md:2

```rust
# use std::sync::Arc;
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
logger.before_logging(Arc::new(|activity| {
    activity.properties.insert("ip".into(), "127.0.0.1".into());
    Ok(())
}));
logger.before_logging(Arc::new(|activity| {
    activity.properties.insert("user_agent".into(), "My app".into());
    Ok(())
}));
# let activity = logger.activity(&mut database).log("edited")?.unwrap();
# assert_eq!(activity.properties["ip"], "127.0.0.1");
# assert_eq!(activity.properties["user_agent"], "My app");
# Ok(())
# }
```

## docs/advanced-usage/before-logging-hook.md:3

```rust
use spatie_activitylog::{ActivityMigration, Database};
use spatie_laravel_contracts::database::{Column, ColumnType};

let migration = ActivityMigration {
    extra_columns: vec![Column {
        name: "batch_uuid".into(),
        kind: ColumnType::Text,
        nullable: true,
    }],
    ..ActivityMigration::default()
};
# let mut database = spatie_laravel_standin::database::SqliteDatabase::memory().unwrap();
database.migrate(&[&migration])?;
database.create_index("activity_log", &["batch_uuid"])?;
# Ok::<(), spatie_activitylog::Error>(())
```

## docs/advanced-usage/before-logging-hook.md:4

```rust
# use std::sync::Arc;
# use spatie_activitylog::ActivityLog;
# let logger = ActivityLog::default();
use uuid::Uuid;

let batch_uuid = Uuid::new_v4().to_string();
logger.before_logging(Arc::new(move |activity| {
    activity.extra.insert("batch_uuid".into(), batch_uuid.clone().into());
    Ok(())
}));
```

## docs/advanced-usage/buffering.md:1

```rust
use spatie_laravel_contracts::Config as _;
use spatie_laravel_standin::JsonConfig;
# fn main() -> spatie_activitylog::Result<()> {
let mut config = JsonConfig::default();
config.set("activitylog.buffer.enabled", serde_json::json!(true))?;
# Ok(())
# }
```

## docs/advanced-usage/buffering.md:2

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, BufferConfig, Config, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::new(Config { buffer: BufferConfig { enabled: true }, ..Config::default() });
let activity = logger.activity(&mut database).log("some activity")?.unwrap();

// With buffering enabled, activity.id will be None here.
// The activity will be saved when the request scope ends.
# assert_eq!(activity.id, None);
# logger.flush(&mut database)?;
# let saved = logger.query(&database, &ActivityQuery::default())?;
# assert!(saved[0].id.is_some());
# Ok(())
# }
```

## docs/advanced-usage/causer-resolver.md:1

```rust
# use spatie_activitylog::{ActivityLog, ModelRef};
# let logger = ActivityLog::default();
# let admin = ModelRef { kind: "user".into(), id: 7.into() };
logger.with_causer(Some(admin.clone()), || {
    // All activities here will have admin as causer.
});

logger.default_causer(Some(admin));
```

## docs/advanced-usage/causer-resolver.md:2

```rust
use std::sync::Arc;
use spatie_activitylog::{ActivityLog, Database, ModelRef};
use spatie_laravel_contracts::{Runtime, resolve};
# use spatie_activitylog::{ActivitylogServiceProvider, Result};
use spatie_laravel_standin::database::SqliteDatabase;
# use spatie_laravel_standin::{Application, JsonConfig};
# fn main() -> Result<()> {
# let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider])?;
# let directory = tempfile::tempdir().unwrap();
# let path = directory.path().join("app.sqlite");
# let mut database = SqliteDatabase::open(&path)?;
# database.create_keyed_table(&spatie_laravel_contracts::database::Table { name: "users".into(), columns: vec![], unique: vec![] }, false)?;
# database.insert("users", &Default::default())?;
let logger = resolve::<ActivityLog>(app.container())?;

logger.resolve_using(Arc::new(move |_subject, _guard| {
    let database = SqliteDatabase::open(&path)?;
    let user = database.find_keyed("users", &1.into())?;
    user.map(|user| Ok(ModelRef {
        kind: "user".into(),
        id: serde_json::from_value(user["id"].clone())?,
    })).transpose()
}));
# assert_eq!(logger.resolve_causer(None)?.unwrap().id, 1.into());
# Ok(())
# }
```

## docs/advanced-usage/causer-resolver.md:3

```rust
# use spatie_activitylog::{ActivityLog, Result};
# fn main() -> Result<()> {
# let logger = ActivityLog::default();
let causer = logger.resolve_causer(None)?;
# assert_eq!(causer, None);
# Ok(())
# }
```

## docs/advanced-usage/causer-resolver.md:4

```rust
# use spatie_activitylog::{ActivityLog, Causer};
# use std::sync::Arc;
# let logger = ActivityLog::default();
logger.resolve_using(Arc::new(|subject, _guard| {
    Ok(match subject {
        Some(Causer::Model(model)) => Some(model.clone()),
        _ => None,
    })
}));
```

## docs/advanced-usage/causer-resolver.md:5

```rust
# use spatie_activitylog::{ActivityLog, ModelRef};
# let logger = ActivityLog::default();
# let causer = ModelRef { kind: "user".into(), id: 7.into() };
logger.default_causer(Some(causer));
logger.default_causer(None);
```

## docs/advanced-usage/causer-resolver.md:6

```rust
# use spatie_activitylog::{ActivityLog, ModelRef};
# let logger = ActivityLog::default();
# let causer = ModelRef { kind: "user".into(), id: 7.into() };
logger.with_causer(Some(causer), || {
    // ...
});
```

## docs/advanced-usage/customizing-actions.md:1

```rust
use std::sync::mpsc::Sender;
use spatie_activitylog::{Activity, Database, Error, LogActivityAction, Result};

struct CustomLogActivityAction { queue: Sender<Activity> }

impl LogActivityAction for CustomLogActivityAction {
    fn save(&self, _database: &mut dyn Database, _table: &str, activity: &mut Activity) -> Result<()> {
        // Dispatch to a worker instead of saving synchronously.
        self.queue.send(activity.clone()).map_err(|error| Error::Backend(error.to_string()))
    }
}
# let (queue, worker) = std::sync::mpsc::channel();
# let action = CustomLogActivityAction { queue };
# let mut database = spatie_laravel_standin::database::SqliteDatabase::memory().unwrap();
# let mut activity = Activity::new(None, 0);
# activity.description = "queued".into();
# action.save(&mut database, "activity_log", &mut activity).unwrap();
# assert_eq!(worker.recv().unwrap().description, "queued");
```

## docs/advanced-usage/customizing-actions.md:2

```rust
use std::sync::Arc;
# use spatie_activitylog::{Activity, ActivityLog, Database, Error, LogActivityAction, Result};
# struct CustomLogActivityAction { queue: std::sync::mpsc::Sender<spatie_activitylog::Activity> }
# impl LogActivityAction for CustomLogActivityAction {
#     fn save(&self, _database: &mut dyn Database, _table: &str, activity: &mut Activity) -> Result<()> {
#         self.queue.send(activity.clone()).map_err(|error| Error::Backend(error.to_string()))
#     }
# }
# let (queue, worker) = std::sync::mpsc::channel();
let mut logger = ActivityLog::default();
logger.log_action = Arc::new(CustomLogActivityAction { queue });
# let mut database = spatie_laravel_standin::database::SqliteDatabase::memory().unwrap();
# let mut activity = Activity::new(None, 0);
# activity.description = "queued".into();
# logger.log_action.save(&mut database, "activity_log", &mut activity).unwrap();
# assert_eq!(worker.recv().unwrap().description, "queued");
```

## docs/advanced-usage/customizing-actions.md:3

```rust
use spatie_activitylog::{Activity, LogActivityAction, Result};

struct RedactPasswordAction;

impl LogActivityAction for RedactPasswordAction {
    fn transform_changes(&self, activity: &mut Activity) -> Result<()> {
        for key in ["attributes", "old"] {
            if let Some(values) = activity.attribute_changes.get_mut(key).and_then(|value| value.as_object_mut()) {
                values.remove("password");
            }
        }
        Ok(())
    }
}
# let mut activity = Activity::new(None, 0);
# activity.attribute_changes = serde_json::json!({"attributes": {"password": "secret", "name": "Freek"}, "old": {"password": "old"}}).as_object().unwrap().clone();
# RedactPasswordAction.transform_changes(&mut activity).unwrap();
# assert_eq!(activity.attribute_changes["attributes"], serde_json::json!({"name": "Freek"}));
# assert_eq!(activity.attribute_changes["old"], serde_json::json!({}));
```

## docs/advanced-usage/define-causer-for-runtime.md:1

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityModel, ActivityQuery, ActivitylogServiceProvider, Database, Model, ModelRef, Result};
# use spatie_laravel_contracts::{Runtime, ServiceProvider, resolve, database::{Column, ColumnType, Table}};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct Product { id: Option<i64>, name: String }
# impl Model for Product {
#     const TABLE: &'static str = "products";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
# impl ActivityModel for Product {}
# struct AppServiceProvider;
# impl ServiceProvider for AppServiceProvider {
#     fn register(&self, runtime: &mut dyn Runtime) -> Result<()> { ActivitylogServiceProvider::observe::<Product>(runtime, "product") }
# }
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# database.create_table(&Table { name: "products".into(), columns: vec![Column { name: "name".into(), kind: ColumnType::Text, nullable: false }], unique: vec![] })?;
# let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider, &AppServiceProvider])?;
# let logger = resolve::<ActivityLog>(app.container())?;
# let mut product = Product { id: None, name: "Old name".into() };
# app.models::<Product>(&mut database).save(&mut product)?;
# let admin = ModelRef { kind: "user".into(), id: 7.into() };
logger.with_causer(Some(admin.clone()), || -> Result<()> {
    product.name = "New name".into();
    app.models::<Product>(&mut database).save(&mut product)?;
    // This activity will have admin as the causer.
    Ok(())
})?;

// The previous causer is restored here.
# let activities = logger.query(&database, &ActivityQuery::default())?;
# assert_eq!(activities.last().unwrap().causer, Some(admin));
# assert_eq!(logger.resolve_causer(None)?, None);
# Ok(())
# }
```

## docs/advanced-usage/define-causer-for-runtime.md:2

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityModel, ActivityQuery, ActivitylogServiceProvider, Database, Model, ModelRef, Result};
# use spatie_laravel_contracts::{Runtime, ServiceProvider, resolve, database::{Column, ColumnType, Table}};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct Product { id: Option<i64>, name: String }
# impl Model for Product {
#     const TABLE: &'static str = "products";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
# impl ActivityModel for Product {}
# struct AppServiceProvider;
# impl ServiceProvider for AppServiceProvider {
#     fn register(&self, runtime: &mut dyn Runtime) -> Result<()> { ActivitylogServiceProvider::observe::<Product>(runtime, "product") }
# }
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# database.create_table(&Table { name: "products".into(), columns: vec![Column { name: "name".into(), kind: ColumnType::Text, nullable: false }], unique: vec![] })?;
# let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider, &AppServiceProvider])?;
# let logger = resolve::<ActivityLog>(app.container())?;
# let mut product = Product { id: None, name: "Old name".into() };
# app.models::<Product>(&mut database).save(&mut product)?;
# let admin = ModelRef { kind: "user".into(), id: 7.into() };
logger.default_causer(Some(admin.clone()));

product.name = "New name".into();
app.models::<Product>(&mut database).save(&mut product)?;

let activities = logger.query(&database, &ActivityQuery::default())?;
assert_eq!(activities.last().unwrap().causer, Some(admin));
# Ok(())
# }
```

## docs/advanced-usage/disabling-logging.md:1

```rust
use spatie_activitylog::ActivityLog;
# let logger = ActivityLog::default();
logger.disable_logging();
# assert!(!logger.is_enabled());
```

## docs/advanced-usage/disabling-logging.md:2

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
logger.without_logging(|| {
    // ...
#   assert!(logger.activity(&mut database).log("not saved").unwrap().is_none());
});
# assert!(logger.is_enabled());
# Ok(())
# }
```

## docs/advanced-usage/log-options.md:1

```rust
use serde::{Deserialize, Serialize};
use spatie_activitylog::{ActivityModel, Model};

#[derive(Deserialize, Serialize)]
struct YourModel { id: Option<i64>, name: String }

impl Model for YourModel {
    const TABLE: &'static str = "your_models";
    fn id(&self) -> Option<i64> { self.id }
    fn set_id(&mut self, id: i64) { self.id = Some(id); }
}

impl ActivityModel for YourModel {}
```

## docs/advanced-usage/log-options.md:2

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
# use spatie_activitylog::Model;
# #[derive(serde::Serialize, serde::Deserialize)]
# struct YourModel { id: Option<i64>, name: String }
# impl Model for YourModel { const TABLE: &'static str = "your_models"; fn fillable(&self) -> Vec<String> { vec!["name".into()] } }

impl ActivityModel for YourModel {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
            .log_fillable()
            .log_only_dirty()
    }
}
```

## docs/advanced-usage/log-options.md:3

```rust
use spatie_activitylog::LogOptions;

let options = LogOptions::defaults();
assert_eq!(options.log_name, None);
assert!(options.log_empty_changes);
assert!(!options.log_fillable);
assert!(!options.log_only_dirty);
assert!(!options.log_unguarded);
assert!(options.log_attributes.is_empty());
assert!(options.log_except_attributes.is_empty());
assert!(options.dont_log_if_attributes_changed_only.is_empty());
assert!(options.attribute_raw_values.is_empty());
assert!(options.description_for_event.is_none());
```

## docs/advanced-usage/log-options.md:4

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults();
```

## docs/advanced-usage/log-options.md:5

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_all();
```

## docs/advanced-usage/log-options.md:6

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_unguarded();
```

## docs/advanced-usage/log-options.md:7

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_fillable();
```

## docs/advanced-usage/log-options.md:8

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().dont_log_fillable();
```

## docs/advanced-usage/log-options.md:9

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_only_dirty();
```

## docs/advanced-usage/log-options.md:10

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_only(["name", "text"]);
```

## docs/advanced-usage/log-options.md:11

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_except(["password"]);
```

## docs/advanced-usage/log-options.md:12

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().dont_log_if_attributes_changed_only(["updated_at"]);
```

## docs/advanced-usage/log-options.md:13

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().dont_log_empty_changes();
```

## docs/advanced-usage/log-options.md:14

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_empty_changes();
```

## docs/advanced-usage/log-options.md:15

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().use_log_name("system");
```

## docs/advanced-usage/log-options.md:16

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().use_attribute_raw_values(["name"]);
```

## docs/advanced-usage/log-options.md:17

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults()
    .set_description_for_event(|event| format!("This model has been {event}"));
```

## docs/advanced-usage/logging-model-events.md:1

```rust
use serde::{Deserialize, Serialize};
use spatie_activitylog::{ActivityModel, Model};

#[derive(Deserialize, Serialize)]
struct NewsItem { id: Option<i64>, name: String, text: String }

impl Model for NewsItem {
    const TABLE: &'static str = "news_items";
    fn id(&self) -> Option<i64> { self.id }
    fn set_id(&mut self, id: i64) { self.id = Some(id); }
}

impl ActivityModel for NewsItem {}
```

## docs/advanced-usage/logging-model-events.md:2

```rust
use spatie_activitylog::{ActivitylogServiceProvider, Result};
use spatie_laravel_contracts::{Runtime, ServiceProvider};
# use spatie_activitylog::{ActivityModel, Model};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
# impl ActivityModel for NewsItem {}

struct AppServiceProvider;

impl ServiceProvider for AppServiceProvider {
    fn register(&self, runtime: &mut dyn Runtime) -> Result<()> {
        ActivitylogServiceProvider::observe::<NewsItem>(runtime, "news_item")
    }
}
# let _ = AppServiceProvider;
```

## docs/advanced-usage/logging-model-events.md:3

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
# use spatie_activitylog::Model;
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }

impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().log_only(["name", "text"])
    }
}
```

## docs/advanced-usage/logging-model-events.md:4

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityModel, ActivityQuery, ActivitylogServiceProvider, Database, LogOptions, Model, Result};
# use spatie_laravel_contracts::{Runtime, ServiceProvider, resolve, database::{Column, ColumnType, Table}};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
# impl ActivityModel for NewsItem {
#     fn get_activitylog_options(&self) -> LogOptions { LogOptions::defaults().log_only(["name", "text"]) }
# }
# struct AppServiceProvider;
# impl ServiceProvider for AppServiceProvider {
#     fn register(&self, runtime: &mut dyn Runtime) -> Result<()> { ActivitylogServiceProvider::observe::<NewsItem>(runtime, "news_item") }
# }
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# database.create_table(&Table { name: "news_items".into(), columns: ["name", "text"].into_iter().map(|name| Column { name: name.into(), kind: ColumnType::Text, nullable: false }).collect(), unique: vec![] })?;
# let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider, &AppServiceProvider])?;
# let logger = resolve::<ActivityLog>(app.container())?;
let mut news_item = NewsItem {
    id: None,
    name: "original name".into(),
    text: "Lorem".into(),
};
app.models::<NewsItem>(&mut database).save(&mut news_item)?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let activity = activities.last().unwrap();

assert_eq!(activity.description, "created");
assert_eq!(activity.subject.as_ref().unwrap().id, news_item.id.unwrap().into());
assert_eq!(activity.attribute_changes, serde_json::json!({
    "attributes": {"name": "original name", "text": "Lorem"}
}).as_object().unwrap().clone());
# Ok(())
# }
```

## docs/advanced-usage/logging-model-events.md:5

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityModel, ActivityQuery, ActivitylogServiceProvider, Database, LogOptions, Model, Result};
# use spatie_laravel_contracts::{Runtime, ServiceProvider, resolve, database::{Column, ColumnType, Table}};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
# impl ActivityModel for NewsItem {
#     fn get_activitylog_options(&self) -> LogOptions { LogOptions::defaults().log_only(["name", "text"]) }
# }
# struct AppServiceProvider;
# impl ServiceProvider for AppServiceProvider {
#     fn register(&self, runtime: &mut dyn Runtime) -> Result<()> { ActivitylogServiceProvider::observe::<NewsItem>(runtime, "news_item") }
# }
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# database.create_table(&Table { name: "news_items".into(), columns: ["name", "text"].into_iter().map(|name| Column { name: name.into(), kind: ColumnType::Text, nullable: false }).collect(), unique: vec![] })?;
# let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider, &AppServiceProvider])?;
# let logger = resolve::<ActivityLog>(app.container())?;
# let mut news_item = NewsItem { id: None, name: "original name".into(), text: "Lorem".into() };
# app.models::<NewsItem>(&mut database).save(&mut news_item)?;
news_item.name = "updated name".into();
app.models::<NewsItem>(&mut database).save(&mut news_item)?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let activity = activities.last().unwrap();

assert_eq!(activity.description, "updated");
assert_eq!(activity.subject.as_ref().unwrap().id, news_item.id.unwrap().into());
# assert_eq!(activity.attribute_changes, serde_json::json!({"attributes": {"name": "updated name", "text": "Lorem"}, "old": {"name": "original name", "text": "Lorem"}}).as_object().unwrap().clone());
# Ok(())
# }
```

## docs/advanced-usage/logging-model-events.md:6

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityModel, ActivityQuery, ActivitylogServiceProvider, Database, LogOptions, Model, Result};
# use spatie_laravel_contracts::{Runtime, ServiceProvider, resolve, database::{Column, ColumnType, Table}};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
# impl ActivityModel for NewsItem {
#     fn get_activitylog_options(&self) -> LogOptions { LogOptions::defaults().log_only(["name", "text"]) }
# }
# struct AppServiceProvider;
# impl ServiceProvider for AppServiceProvider {
#     fn register(&self, runtime: &mut dyn Runtime) -> Result<()> { ActivitylogServiceProvider::observe::<NewsItem>(runtime, "news_item") }
# }
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# database.create_table(&Table { name: "news_items".into(), columns: ["name", "text"].into_iter().map(|name| Column { name: name.into(), kind: ColumnType::Text, nullable: false }).collect(), unique: vec![] })?;
# let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider, &AppServiceProvider])?;
# let logger = resolve::<ActivityLog>(app.container())?;
# let mut news_item = NewsItem { id: None, name: "updated name".into(), text: "Lorem".into() };
# app.models::<NewsItem>(&mut database).save(&mut news_item)?;
app.models::<NewsItem>(&mut database).delete(&news_item)?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let activity = activities.last().unwrap();

assert_eq!(activity.description, "deleted");
assert_eq!(activity.attribute_changes, serde_json::json!({
    "old": {"name": "updated name", "text": "Lorem"}
}).as_object().unwrap().clone());
# Ok(())
# }
```

## docs/advanced-usage/logging-model-events.md:7

```rust
# use spatie_activitylog::{ActivityModel, Model};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64> }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
impl ActivityModel for NewsItem {
    fn events_to_be_recorded(&self) -> Vec<String> {
        vec!["deleted".into()]
    }
}
```

## docs/advanced-usage/logging-model-events.md:8

```rust
# use spatie_activitylog::{ActivityModel, Model};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64> }
# impl Model for NewsItem { const TABLE: &'static str = "news_items"; }
impl ActivityModel for NewsItem {
    fn events_to_be_recorded(&self) -> Vec<String> {
        vec!["updated".into(), "deleted".into(), "restored".into()]
    }
}
```

## docs/advanced-usage/logging-model-events.md:9

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
# use spatie_activitylog::Model;
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String }
# impl Model for NewsItem { const TABLE: &'static str = "news_items"; }
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
            .set_description_for_event(|event_name| format!("This model has been {event_name}"))
    }
}
```

## docs/advanced-usage/logging-model-events.md:10

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityModel, ActivityQuery, ActivitylogServiceProvider, Database, LogOptions, Model, Result};
# use spatie_laravel_contracts::{Runtime, ServiceProvider, resolve, database::{Column, ColumnType, Table}};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
# impl ActivityModel for NewsItem {
#     fn get_activitylog_options(&self) -> LogOptions { LogOptions::defaults().set_description_for_event(|event_name| format!("This model has been {event_name}")) }
# }
# struct AppServiceProvider;
# impl ServiceProvider for AppServiceProvider {
#     fn register(&self, runtime: &mut dyn Runtime) -> Result<()> { ActivitylogServiceProvider::observe::<NewsItem>(runtime, "news_item") }
# }
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# database.create_table(&Table { name: "news_items".into(), columns: ["name", "text"].into_iter().map(|name| Column { name: name.into(), kind: ColumnType::Text, nullable: false }).collect(), unique: vec![] })?;
# let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider, &AppServiceProvider])?;
# let logger = resolve::<ActivityLog>(app.container())?;
let mut news_item = NewsItem {
    id: None,
    name: "original name".into(),
    text: "Lorem".into(),
};
app.models::<NewsItem>(&mut database).save(&mut news_item)?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let activity = activities.last().unwrap();

assert_eq!(activity.description, "This model has been created");
# Ok(())
# }
```

## docs/advanced-usage/logging-model-events.md:11

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
# use spatie_activitylog::Model;
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String }
# impl Model for NewsItem { const TABLE: &'static str = "news_items"; }
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().use_log_name("system")
    }
}
```

## docs/advanced-usage/logging-model-events.md:12

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
# use spatie_activitylog::Model;
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String }
# impl Model for NewsItem { const TABLE: &'static str = "news_items"; }
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
            .log_only(["name", "text"])
            .dont_log_if_attributes_changed_only(["text"])
    }
}
```

## docs/advanced-usage/logging-model-events.md:13

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
# use spatie_activitylog::Model;
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String }
# impl Model for NewsItem { const TABLE: &'static str = "news_items"; }
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().log_only(["name", "text"]).log_only_dirty()
    }
}
```

## docs/advanced-usage/logging-model-events.md:14

```rust
use spatie_activitylog::{ActivityModel, LogOptions, Model};
use spatie_laravel_contracts::orm::Relation;
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String, user_id: Option<i64> }

impl Model for NewsItem {
    const TABLE: &'static str = "news_items";
#   fn id(&self) -> Option<i64> { self.id }
#   fn set_id(&mut self, id: i64) { self.id = Some(id); }
    fn fillable(&self) -> Vec<String> {
        vec!["name".into(), "text".into(), "user_id".into()]
    }
    fn relations() -> Vec<Relation> {
        vec![Relation::belongs_to("user", "user", "user_id")]
    }
}

impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().log_only(["name", "text", "user.name"])
    }
}
```

## docs/advanced-usage/logging-model-events.md:15

```rust
use spatie_activitylog::{ActivityModel, LogOptions, Model};
use spatie_laravel_contracts::orm::{AttributeCast, Cast};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, preferences: serde_json::Value }

impl Model for NewsItem {
    const TABLE: &'static str = "news_items";
#   fn id(&self) -> Option<i64> { self.id }
#   fn set_id(&mut self, id: i64) { self.id = Some(id); }
    fn fillable(&self) -> Vec<String> {
        vec!["preferences".into(), "name".into()]
    }
    fn casts() -> Vec<AttributeCast> {
        vec![AttributeCast { attribute: "preferences".into(), cast: Cast::Json }]
    }
}

impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
            .log_only(["preferences->notifications->status", "preferences->hero_url"])
    }
}
```

## docs/advanced-usage/logging-model-events.md:16

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityModel, ActivityQuery, ActivitylogServiceProvider, Database, LogOptions, Model, Result};
# use spatie_laravel_contracts::{Runtime, ServiceProvider, resolve, database::{Column, ColumnType, Table}};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, preferences: serde_json::Value }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
# impl ActivityModel for NewsItem {
#     fn get_activitylog_options(&self) -> LogOptions { LogOptions::defaults().log_only(["preferences->notifications->status", "preferences->hero_url"]) }
# }
# struct AppServiceProvider;
# impl ServiceProvider for AppServiceProvider {
#     fn register(&self, runtime: &mut dyn Runtime) -> Result<()> { ActivitylogServiceProvider::observe::<NewsItem>(runtime, "news_item") }
# }
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# database.create_table(&Table { name: "news_items".into(), columns: vec![Column { name: "name".into(), kind: ColumnType::Text, nullable: false }, Column { name: "preferences".into(), kind: ColumnType::Json, nullable: false }], unique: vec![] })?;
# let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider, &AppServiceProvider])?;
# let logger = resolve::<ActivityLog>(app.container())?;
let mut news_item = NewsItem {
    id: None,
    name: "Title".into(),
    preferences: serde_json::json!({
        "notifications": {"status": "off"},
        "hero_url": ""
    }),
};
app.models::<NewsItem>(&mut database).save(&mut news_item)?;

news_item.preferences = serde_json::json!({
    "notifications": {"status": "on"},
    "hero_url": "http://example.com/hero.png"
});
app.models::<NewsItem>(&mut database).save(&mut news_item)?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let last_activity = activities.last().unwrap();

let changes = &last_activity.attribute_changes;
# assert_eq!(changes, serde_json::json!({"attributes": {"preferences": {"notifications": {"status": "on"}, "hero_url": "http://example.com/hero.png"}}, "old": {"preferences": {"notifications": {"status": "off"}, "hero_url": ""}}}).as_object().unwrap());
# Ok(())
# }
```

## docs/advanced-usage/logging-model-events.md:17

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
# use spatie_activitylog::Model;
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String }
# impl Model for NewsItem { const TABLE: &'static str = "news_items"; }
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
            .log_only(["text"])
            .log_only_dirty()
            .dont_log_empty_changes()
    }
}
```

## docs/advanced-usage/logging-model-events.md:18

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
# use spatie_activitylog::Model;
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64> }
# impl Model for NewsItem { const TABLE: &'static str = "news_items"; }
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().log_all().log_except(["password", "remember_token"])
    }
}
```

## docs/advanced-usage/logging-model-events.md:19

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, Result};
use spatie_laravel_contracts::{Runtime, orm::Authentication, resolve};
# use spatie_activitylog::ActivitylogServiceProvider;
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider])?;
# let logger = resolve::<ActivityLog>(app.container())?;
# resolve::<Authentication>(app.container())?.login("web", "user", 7);
let auth = resolve::<Authentication>(app.container())?;
let user = auth.user("web", None).unwrap();
let activities = logger.query(&database, &ActivityQuery::default().caused_by(user))?;
# assert!(activities.is_empty());
# Ok(())
# }
```

## docs/advanced-usage/logging-model-events.md:20

```rust
use spatie_activitylog::{ActivityModel, LogOptions, Model};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct User { id: Option<i64>, name: String }
# impl Model for User {
#     const TABLE: &'static str = "users";
#     fn fillable(&self) -> Vec<String> { vec!["name".into()] }
# }
impl ActivityModel for User {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().log_fillable()
    }
}
```

## docs/advanced-usage/logging-model-events.md:21

```rust
# use spatie_activitylog::ActivityQuery;
enum ActivityEvent { Created, Updated, Deleted, Restored }

impl From<ActivityEvent> for String {
    fn from(event: ActivityEvent) -> Self {
        match event {
            ActivityEvent::Created => "created".into(),
            ActivityEvent::Updated => "updated".into(),
            ActivityEvent::Deleted => "deleted".into(),
            ActivityEvent::Restored => "restored".into(),
        }
    }
}

assert_eq!(String::from(ActivityEvent::Created), "created");
assert_eq!(String::from(ActivityEvent::Updated), "updated");
assert_eq!(String::from(ActivityEvent::Deleted), "deleted");
assert_eq!(String::from(ActivityEvent::Restored), "restored");
```

## docs/advanced-usage/logging-model-events.md:22

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# enum ActivityEvent { Created, Updated }
# impl From<ActivityEvent> for String { fn from(event: ActivityEvent) -> Self { match event { ActivityEvent::Created => "created".into(), ActivityEvent::Updated => "updated".into() } } }
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let activities = logger.query(&database,
    &ActivityQuery::default().for_event(ActivityEvent::Created))?;

logger.activity(&mut database).event(ActivityEvent::Updated).log("...")?;
# assert!(activities.is_empty());
# assert_eq!(logger.query(&database, &ActivityQuery::default())?[0].event.as_deref(), Some("updated"));
# Ok(())
# }
```

## docs/advanced-usage/logging-model-events.md:23

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, ModelRef, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
# let news_item = ModelRef { kind: "news_item".into(), id: 42.into() };
# let user = ModelRef { kind: "user".into(), id: 7.into() };
let subject_activities = logger.query(&database,
    &ActivityQuery::default().for_subject(news_item.clone()))?;

let caused_activities = logger.query(&database,
    &ActivityQuery::default().caused_by(user.clone()))?;

let updated_activities = logger.query(&database,
    &ActivityQuery::default().for_event("updated"))?;

let activities = logger.query(&database, &ActivityQuery::default()
    .for_subject(news_item)
    .caused_by(user)
    .for_event("updated"))?;
# assert!(activities.is_empty());
# assert!(subject_activities.is_empty());
# assert!(caused_activities.is_empty());
# assert!(updated_activities.is_empty());
# Ok(())
# }
```

## docs/advanced-usage/logging-model-events.md:24

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityModel, ActivityQuery, ActivitylogServiceProvider, Database, Model, Result};
# use spatie_laravel_contracts::{Runtime, ServiceProvider, resolve, database::{Column, ColumnType, Table}};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
#[derive(serde::Serialize, serde::Deserialize)]
struct NewsItem {
    id: Option<i64>,
    name: String,
    text: String,
    #[serde(skip)]
    logging_disabled: bool,
}
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }

impl ActivityModel for NewsItem {
    fn activity_logging_enabled(&self) -> bool { !self.logging_disabled }
}
# struct AppServiceProvider;
# impl ServiceProvider for AppServiceProvider {
#     fn register(&self, runtime: &mut dyn Runtime) -> Result<()> { ActivitylogServiceProvider::observe::<NewsItem>(runtime, "news_item") }
# }
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# database.create_table(&Table { name: "news_items".into(), columns: ["name", "text"].into_iter().map(|name| Column { name: name.into(), kind: ColumnType::Text, nullable: false }).collect(), unique: vec![] })?;
# let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider, &AppServiceProvider])?;
# let logger = resolve::<ActivityLog>(app.container())?;

let mut news_item = NewsItem {
    id: None,
    name: "original name".into(),
    text: "Lorem".into(),
    logging_disabled: false,
};
app.models::<NewsItem>(&mut database).save(&mut news_item)?;

news_item.logging_disabled = true;
news_item.name = "The new name is not logged".into();
app.models::<NewsItem>(&mut database).save(&mut news_item)?;
# assert_eq!(logger.query(&database, &ActivityQuery::default())?.len(), 1);
# Ok(())
# }
```

## docs/advanced-usage/logging-model-events.md:25

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityModel, ActivityQuery, ActivitylogServiceProvider, Database, Model, Result};
# use spatie_laravel_contracts::{Runtime, ServiceProvider, resolve, database::{Column, ColumnType, Table}};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String, #[serde(skip)] logging_disabled: bool }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
# impl ActivityModel for NewsItem {
#     fn activity_logging_enabled(&self) -> bool { !self.logging_disabled }
# }
# struct AppServiceProvider;
# impl ServiceProvider for AppServiceProvider {
#     fn register(&self, runtime: &mut dyn Runtime) -> Result<()> { ActivitylogServiceProvider::observe::<NewsItem>(runtime, "news_item") }
# }
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# database.create_table(&Table { name: "news_items".into(), columns: ["name", "text"].into_iter().map(|name| Column { name: name.into(), kind: ColumnType::Text, nullable: false }).collect(), unique: vec![] })?;
# let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider, &AppServiceProvider])?;
# let logger = resolve::<ActivityLog>(app.container())?;
let mut news_item = NewsItem {
    id: None,
    name: "original name".into(),
    text: "Lorem".into(),
    logging_disabled: false,
};
app.models::<NewsItem>(&mut database).save(&mut news_item)?;

news_item.logging_disabled = true;
news_item.name = "The new name is not logged".into();
app.models::<NewsItem>(&mut database).save(&mut news_item)?;
# assert_eq!(logger.query(&database, &ActivityQuery::default())?.len(), 1);

news_item.logging_disabled = false;
news_item.name = "The new name is logged".into();
app.models::<NewsItem>(&mut database).save(&mut news_item)?;
# let activities = logger.query(&database, &ActivityQuery::default())?;
# assert_eq!(activities.len(), 2);
# assert_eq!(activities[1].description, "updated");
# Ok(())
# }
```

## docs/advanced-usage/logging-model-events.md:26

```rust
# use spatie_activitylog::{Activity, ActivityModel, Model, Result};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64> }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
impl ActivityModel for NewsItem {
    fn before_activity_logged(&self, activity: &mut Activity, event: &str) -> Result<()> {
        activity.description = format!("activity.logs.message.{event}");
        Ok(())
    }
}
```

## docs/advanced-usage/logging-model-events.md:27

```rust
use spatie_activitylog::{ActivityModel, Model};

#[derive(serde::Serialize, serde::Deserialize)]
struct PivotModel { id: Option<i64> }

impl Model for PivotModel {
    const TABLE: &'static str = "pivot_models";
    fn id(&self) -> Option<i64> { self.id }
    fn set_id(&mut self, id: i64) { self.id = Some(id); }
}

impl ActivityModel for PivotModel {}
```

## docs/advanced-usage/using-multiple-logs.md:1

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
logger.activity(&mut database).log("hi")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let last_activity = activities.last().unwrap();

assert_eq!(last_activity.log_name.as_deref(), Some("default"));
# Ok(())
# }
```

## docs/advanced-usage/using-multiple-logs.md:2

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
logger.activity(&mut database).in_log("other-log").log("hi")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
assert_eq!(activities.last().unwrap().log_name.as_deref(), Some("other-log"));
# Ok(())
# }
```

## docs/advanced-usage/using-multiple-logs.md:3

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
# use spatie_activitylog::Model;
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64> }
# impl Model for NewsItem { const TABLE: &'static str = "news_items"; }
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().use_log_name("custom_log_name_for_this_model")
    }
}
```

## docs/advanced-usage/using-multiple-logs.md:4

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
enum LogName { Orders, Auth }

impl From<LogName> for String {
    fn from(log: LogName) -> Self {
        match log {
            LogName::Orders => "orders".into(),
            LogName::Auth => "auth".into(),
        }
    }
}

# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
logger.activity(&mut database).in_log(LogName::Orders).log("hi")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
assert_eq!(activities.last().unwrap().log_name.as_deref(), Some("orders"));
# Ok(())
# }
```

## docs/advanced-usage/using-multiple-logs.md:5

```rust
# use spatie_activitylog::{ActivityModel, LogOptions, Model};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64> }
# impl Model for NewsItem { const TABLE: &'static str = "news_items"; }
# enum LogName { Orders }
# impl From<LogName> for String { fn from(_: LogName) -> Self { "orders".into() } }
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().use_log_name(LogName::Orders)
    }
}
```

## docs/advanced-usage/using-multiple-logs.md:6

```rust
# use spatie_activitylog::{Activity, Error, Result};
enum LogName { Orders, Auth }

impl TryFrom<&str> for LogName {
    type Error = Error;
    fn try_from(value: &str) -> Result<Self> {
        match value {
            "orders" => Ok(Self::Orders),
            "auth" => Ok(Self::Auth),
            _ => Err(Error::Invalid(format!("unknown log name: {value}"))),
        }
    }
}
# let activity = Activity::new(Some("orders".into()), 0);
let log_name = activity.log_name.as_deref().map(LogName::try_from).transpose()?;
# assert!(matches!(log_name, Some(LogName::Orders)));
# Ok::<(), Error>(())
```

## docs/advanced-usage/using-multiple-logs.md:7

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
# enum LogName { Orders, Auth }
# impl From<LogName> for String { fn from(value: LogName) -> Self { match value { LogName::Orders => "orders".into(), LogName::Auth => "auth".into() } } }
let activities = logger.query(&database, &ActivityQuery::default().in_log(["other-log"]))?;
let both_logs = logger.query(&database,
    &ActivityQuery::default().in_log(["default", "other-log"]))?;
let orders = logger.query(&database, &ActivityQuery::default().in_log([LogName::Orders]))?;
let orders_and_auth = logger.query(&database,
    &ActivityQuery::default().in_log([LogName::Orders, LogName::Auth]))?;
# assert!(activities.is_empty());
# assert!(both_logs.is_empty());
# assert!(orders.is_empty());
# assert!(orders_and_auth.is_empty());
# Ok(())
# }
```

## docs/advanced-usage/using-placeholders.md:1

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityModel, ActivityQuery, Database, Model, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# #[derive(serde::Serialize, serde::Deserialize)]
# struct Article { id: Option<i64>, name: String }
# impl Model for Article { const TABLE: &'static str = "articles"; fn id(&self) -> Option<i64> { self.id } }
# impl ActivityModel for Article {}
# #[derive(serde::Serialize, serde::Deserialize)]
# struct User { id: Option<i64>, name: String }
# impl Model for User { const TABLE: &'static str = "users"; fn id(&self) -> Option<i64> { self.id } }
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
# let article = Article { id: Some(3), name: "article name".into() };
# let user = User { id: Some(7), name: "user name".into() };
logger.activity(&mut database)
    .performed_on_model(&article)?
    .caused_by_model(&user)?
    .with_properties(serde_json::json!({"laravel": "awesome"}).as_object().unwrap().clone())
    .log("The subject name is :subject.name, the causer name is :causer.name and Laravel is :properties.laravel")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let last_activity = activities.last().unwrap();
assert_eq!(last_activity.description,
    "The subject name is article name, the causer name is user name and Laravel is awesome");
# Ok(())
# }
```

## docs/basic-usage/cleaning-up-the-log.md:1

```rust
# use std::sync::Arc;
# use spatie_activitylog::{ActivityMigration, ActivitylogServiceProvider, Database, DatabaseFactory, Result};
# use spatie_laravel_contracts::{Runtime, instance};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# fn main() -> Result<()> {
# let directory = tempfile::tempdir().unwrap();
# let path = directory.path().join("app.sqlite");
# SqliteDatabase::open(&path)?.migrate(&[&ActivityMigration::default()])?;
# let mut app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider])?;
# instance(app.container_mut(), DatabaseFactory(Arc::new(move || Ok(Box::new(SqliteDatabase::open(&path)?)))))?;
let output = app.run("activitylog:clean", &[])?;
# assert_eq!(output.exit_code, 0);
# Ok(())
# }
```

## docs/basic-usage/cleaning-up-the-log.md:2

```rust
# use std::sync::Arc;
# use spatie_activitylog::{ActivityMigration, ActivitylogServiceProvider, Database, DatabaseFactory, Result};
# use spatie_laravel_contracts::{Runtime, instance};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# fn main() -> Result<()> {
# let directory = tempfile::tempdir().unwrap();
# let path = directory.path().join("app.sqlite");
# SqliteDatabase::open(&path)?.migrate(&[&ActivityMigration::default()])?;
# let mut app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider])?;
# instance(app.container_mut(), DatabaseFactory(Arc::new(move || Ok(Box::new(SqliteDatabase::open(&path)?)))))?;
let output = app.run("activitylog:clean", &["my_log_channel".into()])?;
# assert_eq!(output.exit_code, 0);
# Ok(())
# }
```

## docs/basic-usage/cleaning-up-the-log.md:3

```rust
# use std::sync::Arc;
# use spatie_activitylog::{ActivityMigration, ActivitylogServiceProvider, Database, DatabaseFactory, Result};
# use spatie_laravel_contracts::{Runtime, instance};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# fn main() -> Result<()> {
# let directory = tempfile::tempdir().unwrap();
# let path = directory.path().join("app.sqlite");
# SqliteDatabase::open(&path)?.migrate(&[&ActivityMigration::default()])?;
# let mut app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider])?;
# instance(app.container_mut(), DatabaseFactory(Arc::new(move || Ok(Box::new(SqliteDatabase::open(&path)?)))))?;
let output = app.run("activitylog:clean", &["--days=7".into()])?;
# assert_eq!(output.exit_code, 0);
# Ok(())
# }
```

## docs/basic-usage/logging-activity.md:1

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
let logger = ActivityLog::default();
logger.activity(&mut database).log("Look mum, I logged something")?;
# Ok(())
# }
```

## docs/basic-usage/logging-activity.md:2

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
# logger.activity(&mut database).log("Look mum, I logged something")?;
let activities = logger.query(&database, &ActivityQuery::default())?;
let last_activity = activities.last().unwrap();
assert_eq!(last_activity.description, "Look mum, I logged something");
# Ok(())
# }
```

## docs/basic-usage/logging-activity.md:3

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, ModelRef, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
# let some_content_model = ModelRef { kind: "article".into(), id: 42.into() };
logger.activity(&mut database)
    .performed_on(some_content_model.clone())
    .log("edited")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let last_activity = activities.last().unwrap();

assert_eq!(last_activity.subject, Some(some_content_model));
# Ok(())
# }
```

## docs/basic-usage/logging-activity.md:4

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, ModelRef, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
# let some_content_model = ModelRef { kind: "article".into(), id: 42.into() };
# let user_model = ModelRef { kind: "user".into(), id: 7.into() };
logger.activity(&mut database)
    .caused_by(user_model.clone())?
    .performed_on(some_content_model)
    .log("edited")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let last_activity = activities.last().unwrap();

assert_eq!(last_activity.causer, Some(user_model));
# Ok(())
# }
```

## docs/basic-usage/logging-activity.md:5

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, ModelRef, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
# let some_content_model = ModelRef { kind: "article".into(), id: 42.into() };
# let user_model = ModelRef { kind: "user".into(), id: 7.into() };
logger.activity(&mut database)
    .caused_by(user_model)?
    .performed_on(some_content_model)
    .with_properties(serde_json::json!({"key": "value"}).as_object().unwrap().clone())
    .log("edited")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let last_activity = activities.last().unwrap();

assert_eq!(last_activity.get_property("key"), Some(&serde_json::json!("value")));

let matching_activities: Vec<_> = activities.iter()
    .filter(|activity| activity.get_property("key") == Some(&serde_json::json!("value")))
    .collect();
# assert_eq!(matching_activities.len(), 1);
# Ok(())
# }
```

## docs/basic-usage/logging-activity.md:6

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, ModelRef, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
# let user_model = ModelRef { kind: "user".into(), id: 7.into() };
# let some_content_model = ModelRef { kind: "article".into(), id: 42.into() };
logger.activity(&mut database)
    .caused_by(user_model)?
    .performed_on(some_content_model)
    .created_at(logger.now() - 10 * 86_400)
    .log("created")?;
# Ok(())
# }
```

## docs/basic-usage/logging-activity.md:7

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, ModelRef, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
# let user_model = ModelRef { kind: "user".into(), id: 7.into() };
# let some_content_model = ModelRef { kind: "article".into(), id: 42.into() };
logger.activity(&mut database)
    .caused_by(user_model)?
    .performed_on(some_content_model)
    .event("verified")
    .log("The user has verified the content model.")?;
# Ok(())
# }
```

## docs/basic-usage/logging-activity.md:8

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, ModelRef, Result};
# use spatie_laravel_contracts::database::{Column, ColumnType};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration { extra_columns: vec![Column { name: "my_custom_field".into(), kind: ColumnType::Text, nullable: true }], ..ActivityMigration::default() }])?;
# let logger = ActivityLog::default();
# let user_model = ModelRef { kind: "user".into(), id: 7.into() };
# let some_content_model = ModelRef { kind: "article".into(), id: 42.into() };
logger.activity(&mut database)
    .caused_by(user_model)?
    .performed_on(some_content_model)
    .tap(|activity| {
        activity.extra.insert("my_custom_field".into(), "my special value".into());
        Ok(())
    })?
    .log("edited")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let last_activity = activities.last().unwrap();

assert_eq!(last_activity.extra["my_custom_field"], "my special value");
# Ok(())
# }
```

## docs/installation-and-setup.md:1

```rust
use spatie_activitylog::ActivitylogServiceProvider;
use spatie_laravel_standin::{Application, JsonConfig};
# fn main() -> spatie_activitylog::Result<()> {
let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider])?;
# let _ = app;
# Ok(())
# }
```

## docs/installation-and-setup.md:2

```rust
use spatie_activitylog::{ActivityMigration, Database};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> spatie_activitylog::Result<()> {
# let mut database = SqliteDatabase::memory()?;
database.migrate(&[&ActivityMigration::default()])?;
# Ok(())
# }
```

## docs/installation-and-setup.md:3

```rust
use spatie_activitylog::{BufferConfig, Config};

let config = Config {
    enabled: true,
    clean_after_days: 365,
    default_log_name: Some("default".into()),
    default_auth_driver: None,
    include_soft_deleted_subjects: false,
    default_except_attributes: vec![],
    table_name: "activity_log".into(),
    database_connection: None,
    buffer: BufferConfig { enabled: false },
};
# assert!(config.enabled);
```

## docs/installation-and-setup.md:4

```rust
# use std::sync::Arc;
use spatie_activitylog::{ActivitylogServiceProvider, DatabaseFactory};
use spatie_laravel_contracts::{Runtime, instance};
use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# fn main() -> spatie_activitylog::Result<()> {
# let directory = tempfile::tempdir().unwrap();
# let path = directory.path().join("app.sqlite");
let mut app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider])?;
instance(app.container_mut(), DatabaseFactory(Arc::new(move || {
    Ok(Box::new(SqliteDatabase::open(&path)?))
})))?;
# Ok(())
# }
```

## docs/installation-and-setup.md:5

```rust
use spatie_activitylog::{ActivityMigration, Config};

let config = Config {
    table_name: "my_custom_activity_log".into(),
    database_connection: Some("my_custom_connection".into()),
    ..Config::default()
};
let migration = ActivityMigration {
    table: config.table_name.clone(),
    ..ActivityMigration::default()
};
# assert_eq!(migration.table, "my_custom_activity_log");
```

## docs/introduction.md:1

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
let logger = ActivityLog::default();
logger.activity(&mut database).log("Look mum, I logged something")?;
# Ok(())
# }
```

## docs/introduction.md:2

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let activities = logger.query(&database, &ActivityQuery::default())?;
# assert!(activities.is_empty());
# Ok(())
# }
```

## docs/introduction.md:3

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, ModelRef, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
# let an_eloquent_model = ModelRef { kind: "article".into(), id: 42.into() };
# let user = ModelRef { kind: "user".into(), id: 7.into() };
logger.activity(&mut database)
    .performed_on(an_eloquent_model.clone())
    .caused_by(user.clone())?
    .with_properties(serde_json::json!({"customProperty": "customValue"}).as_object().unwrap().clone())
    .log("Look mum, I logged something")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let last_logged_activity = activities.last().unwrap();

assert_eq!(last_logged_activity.subject, Some(an_eloquent_model));
assert_eq!(last_logged_activity.causer, Some(user));
assert_eq!(last_logged_activity.get_property("customProperty"), Some(&serde_json::json!("customValue")));
assert_eq!(last_logged_activity.description, "Look mum, I logged something");
# Ok(())
# }
```

## docs/introduction.md:4

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityModel, ActivityQuery, ActivitylogServiceProvider, Database, LogOptions, Model, Result};
# use spatie_laravel_contracts::{Runtime, ServiceProvider, resolve, database::{Column, ColumnType, Table}};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# #[derive(serde::Serialize, serde::Deserialize)]
# struct NewsItem { id: Option<i64>, name: String, text: String }
# impl Model for NewsItem {
#     const TABLE: &'static str = "news_items";
#     fn id(&self) -> Option<i64> { self.id }
#     fn set_id(&mut self, id: i64) { self.id = Some(id); }
# }
# impl ActivityModel for NewsItem {
#     fn get_activitylog_options(&self) -> LogOptions { LogOptions::defaults().log_only(["name", "text"]) }
# }
# struct AppServiceProvider;
# impl ServiceProvider for AppServiceProvider {
#     fn register(&self, runtime: &mut dyn Runtime) -> Result<()> { ActivitylogServiceProvider::observe::<NewsItem>(runtime, "news_item") }
# }
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# database.create_table(&Table { name: "news_items".into(), columns: ["name", "text"].into_iter().map(|name| Column { name: name.into(), kind: ColumnType::Text, nullable: false }).collect(), unique: vec![] })?;
# let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider, &AppServiceProvider])?;
# let logger = resolve::<ActivityLog>(app.container())?;
# let mut news_item = NewsItem { id: None, name: "original name".into(), text: "Lorem".into() };
# app.models::<NewsItem>(&mut database).save(&mut news_item)?;
news_item.name = "updated name".into();
app.models::<NewsItem>(&mut database).save(&mut news_item)?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let activity = activities.last().unwrap();

assert_eq!(activity.description, "updated");
assert_eq!(activity.subject.as_ref().unwrap().id, news_item.id.unwrap().into());
# assert_eq!(activity.attribute_changes, serde_json::json!({"attributes": {"name": "updated name", "text": "Lorem"}, "old": {"name": "original name", "text": "Lorem"}}).as_object().unwrap().clone());
# Ok(())
# }
```
