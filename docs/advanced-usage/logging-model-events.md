---
title: Logging model events
weight: 1
---

The package can automatically log events such as when a model is created, updated and deleted. Implement `ActivityModel` on your model to enable logging.

The simplest usage requires no logging options:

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

Register the model once in your service provider. Ordinary model operations will then log activities automatically:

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

This logs `created`, `updated` and `deleted` events, but won't track attribute changes. To also track changes, override `get_activitylog_options`:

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

Define attributes by name, or use `log_all()` to log all attributes. The following examples show options to return from `get_activitylog_options`. See [Log Options](log-options.md) for the full list.

For UUIDs or other string IDs, use a string-key table and implement `key` and `set_key` instead of the integer ID methods:

```rust
use serde::{Deserialize, Serialize};
use spatie_activitylog::{ActivityModel, Key, Model, Result};

#[derive(Deserialize, Serialize)]
struct Document { id: Option<String>, title: String }

impl Model for Document {
    const TABLE: &'static str = "documents";
    fn key(&self) -> Option<Key> { self.id.clone().map(Key::String) }
    fn set_key(&mut self, key: Key) -> Result<()> {
        self.id = Some(key.to_string());
        Ok(())
    }
}

impl ActivityModel for Document {}
```

Create that table with `Database::create_keyed_table(table, true)`. Assign a UUID before saving or override `generate_key` to generate one. The same API accepts ULIDs and other string identifiers.

## Basics of Logging Configuration

To log changes to all fillable attributes, implement `Model::fillable` and chain `log_fillable` on `LogOptions`.

If you use guarded attributes instead, implement `Model::guarded` and chain `log_unguarded` to add all attributes that aren't guarded.

These can be combined with each other and with `log_only`. The final set of logged attributes is the union of all sources.

## Basic example of what is logged

Let's see what gets logged when creating, updating and deleting a news item. Boot your application with `ActivitylogServiceProvider` and the provider above, and create the model's table before saving:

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
# let mut app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider, &AppServiceProvider])?;
app.scope(|app| {
    let logger = resolve::<ActivityLog>(app.container())?;
    let mut news_item = NewsItem { id: None, name: "original name".into(), text: "Lorem".into() };
    app.models::<NewsItem>(&mut database).save(&mut news_item)?;

    let activities = logger.query(&database, &ActivityQuery::default())?;
    let activity = activities.last().unwrap();
    assert_eq!(activity.description, "created");
    assert_eq!(activity.attribute_changes["attributes"]["name"], "original name");

    news_item.name = "updated name".into();
    app.models::<NewsItem>(&mut database).save(&mut news_item)?;

    let activities = logger.query(&database, &ActivityQuery::default())?;
    let activity = activities.last().unwrap();
    assert_eq!(activity.description, "updated");
    assert_eq!(activity.attribute_changes, serde_json::json!({
        "attributes": {"name": "updated name", "text": "Lorem"},
        "old": {"name": "original name", "text": "Lorem"}
    }).as_object().unwrap().clone());

    app.models::<NewsItem>(&mut database).delete(&news_item)?;

    let activities = logger.query(&database, &ActivityQuery::default())?;
    let activity = activities.last().unwrap();
    assert_eq!(activity.description, "deleted");
    assert_eq!(activity.attribute_changes, serde_json::json!({
        "old": {"name": "updated name", "text": "Lorem"}
    }).as_object().unwrap().clone());
    Ok(())
})?;
# Ok(())
# }
```

## Customizing the events being logged

By default the package logs `created`, `updated` and `deleted`. Override `events_to_be_recorded` to choose a subset or include custom events:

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

To exclude an event, return the remaining event names. Include `retrieved` to log model lookups, or use `record_event` for custom lifecycle events.

## Customizing the description

By default the description is the event name. Use `set_description_for_event` to change it:

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults()
    .set_description_for_event(|event| format!("This model has been {event}"));
# assert_eq!(options.description_for_event.unwrap()("created"), "This model has been created");
```

## Customizing the log name

Pass a string to `use_log_name` to use a different log name than the default:

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().use_log_name("system");
```

## Skipping logging when only certain attributes change

Use `dont_log_if_attributes_changed_only` for attributes whose changes alone should not trigger an activity:

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults()
    .log_only(["name", "text"])
    .dont_log_if_attributes_changed_only(["text"]);
```

Changing only `text` will not trigger an activity. If both `name` and `text` change, the activity will still be logged, with both attributes in the changes.

By default `updated_at` is not ignored. Add it to `dont_log_if_attributes_changed_only` if changes to it should not trigger logging.

## Logging only the changed attributes

To log only attributes that actually changed after the update, call `log_only_dirty`:

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_only(["name", "text"]).log_only_dirty();
```

Changing only `name` means only `name` will be logged, and `text` will be left out.

## Logging directly related model attributes

Use dot notation to log an attribute of a directly related model:

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_only(["name", "text", "user.name"]);
```

Declare the relationship in `Model::relations` and register the related model with the framework's model registry:

```rust
use spatie_laravel_contracts::orm::Relation;

let relations = vec![Relation::belongs_to("user", "user", "user_id")];
```

The package loads the related attributes and applies their casts. Use `Model::casts` for scalar, JSON, date, enum or custom casts. Use `Model::attributes` for accessors and `use_attribute_raw_values` to bypass casts and accessors for selected attributes.

## Logging only a specific JSON attribute sub-key

Use arrow notation in `log_only` to log changes to specific sub-keys of a JSON column:

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults()
    .log_only(["preferences->notifications->status", "preferences->hero_url"]);
```

Store `preferences` as a Serde JSON value, or declare a `Cast::Json` in `Model::casts` for a stored JSON string. Only the specified sub-keys will be logged. Other keys inside `preferences` will be left out.

For example, changing the notification status from `off` to `on` gives these changes:

```json
{
    "attributes": {
        "preferences": { "notifications": { "status": "on" }, "hero_url": "http://example.com/hero.png" }
    },
    "old": {
        "preferences": { "notifications": { "status": "off" }, "hero_url": "" }
    }
}
```

## Prevent saving logs that have no changed attribute

Call `dont_log_empty_changes` to prevent storing empty logs. Empty logs can occur when you're tracking specific attributes but none of them actually changed in an update.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults()
    .log_only(["text"])
    .log_only_dirty()
    .dont_log_empty_changes();
```

## Excluding attributes from the log output

If you use wildcard logging but want to exclude certain attributes, use `log_except`:

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_all().log_except(["password", "remember_token"]);
```

The `password` and `remember_token` attributes will never appear in the logged changes. `log_except` removes attributes from the output. Unlike `dont_log_if_attributes_changed_only`, it does not prevent the entire activity from being created.

## Using the CausesActivity trait

To retrieve activities caused by a model, use `ActivityQuery::caused_by` with its `ModelRef`. No extra model trait is needed. `LoggedModels::activities_as_causer` provides the same lookup for standalone model repositories.

## Using the HasActivity trait

Models that both cause and log activities only need `ActivityModel`. Query `ActivityQuery::for_subject` for their subject activities, or `ActivityQuery::caused_by` for their causer activities. The Rust API doesn't need a separate combined trait.

## Using the ActivityEvent enum

The built-in event names are `created`, `updated`, `deleted` and `restored`. You can use strings directly, or define an enum for your application:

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

let query = ActivityQuery::default().for_event(ActivityEvent::Created);
# assert_eq!(query.event.as_deref(), Some("created"));
```

This also works with `PendingActivityLog::event`. All event methods accept strings, so custom event names still work.

## Logging restored events

For soft-deleted models, use the framework's `soft_delete` and `restore` methods. Restoring automatically logs `restored`; the internal update does not create an extra activity. Implement `deleted_at_column` if the model uses a different column name.

## Querying activity

Use `ActivityQuery` to filter activities by subject, causer or event. These filters can be combined:

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, ModelRef, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
# let news_item = ModelRef { kind: "news_item".into(), id: 42.into() };
# let user = ModelRef { kind: "user".into(), id: 7.into() };
let activities = logger.query(&database, &ActivityQuery::default()
    .for_subject(news_item)
    .caused_by(user)
    .for_event("updated"))?;
# assert!(activities.is_empty());
# Ok(())
# }
```

The `in_log` filter is documented in [using multiple logs](using-multiple-logs.md).

## Disabling logging on demand

To disable logging for a specific model instance, return its logging state from `activity_logging_enabled`. This only affects that instance. Use a Serde-skipped field so the state isn't stored as a database column:

```rust
# use spatie_activitylog::{ActivityModel, Model};
#[derive(serde::Serialize, serde::Deserialize)]
struct NewsItem {
    id: Option<i64>,
    name: String,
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

let mut news_item = NewsItem { id: None, name: "original name".into(), logging_disabled: false };
news_item.logging_disabled = true;
# assert!(!news_item.activity_logging_enabled());
```

Saving this instance won't log an activity. To disable all logging for the request, see [disabling logging](disabling-logging.md).

### Enable logging again

Set `news_item.logging_disabled = false` to re-enable logging for that instance.

## Tap Activity before logged from event

Use `before_activity_logged` on your model to fill properties and add custom fields before the activity is saved:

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

## Logging on Pivot Models

To log changes on a pivot model, give the pivot table a primary key and implement `Model` and `ActivityModel` as for any other model. Register its observer with `ActivitylogServiceProvider::observe`. A persisted pivot needs an integer or string key so it can be used as an activity subject.
