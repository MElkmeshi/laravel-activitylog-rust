---
title: Logging model events
weight: 1
---

The package can automatically log events such as when a model is created, updated and deleted. To make this work, implement `ActivityModel` on your model.

The simplest usage requires no configuration at all:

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

struct AppServiceProvider;

impl ServiceProvider for AppServiceProvider {
    fn register(&self, runtime: &mut dyn Runtime) -> Result<()> {
        ActivitylogServiceProvider::observe::<NewsItem>(runtime, "news_item")
    }
}
```

This will log `created`, `updated`, and `deleted` events, but won't track attribute changes. To also track attribute changes, override the `get_activitylog_options()` method. It should return a `LogOptions` instance built from `LogOptions::defaults()` using fluent methods.

The attributes that need to be logged can be defined either by their name, or you can pass the wildcard `["*"]` to log all attributes.

```rust
use spatie_activitylog::{ActivityModel, LogOptions};

impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().log_only(["name", "text"])
    }
}
```

Note that we start from sensible defaults, but any of them can be overridden as needed by chaining fluent methods. Review [Log Options](log-options.md) for a full list of supported options. For UUIDs, ULIDs or other string IDs, implement `Model::key` and `Model::set_key`, return `Key::String`, and create the table with `Database::create_keyed_table(table, true)`. Assign an ID before saving or override `generate_key`.

## Basics of Logging Configuration

If you want to log changes to all the fillable attributes of the model, you can chain `log_fillable()` on the `LogOptions` class. Declare those attributes in `Model::fillable`.

Alternatively, if you have a lot of attributes and used guarded instead of fillable, you can also chain `log_unguarded()` to add all attributes that are not listed in `Model::guarded`.

These can be combined with each other and with `log_only`. The final set of logged attributes is the union of all sources.

## Basic example of what is logged

Let's see what gets logged when creating an instance of that model.

```rust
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
```

Now let's update that `news_item`.

```rust
news_item.name = "updated name".into();
app.models::<NewsItem>(&mut database).save(&mut news_item)?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let activity = activities.last().unwrap();

assert_eq!(activity.description, "updated");
assert_eq!(activity.subject.as_ref().unwrap().id, news_item.id.unwrap().into());
```

Calling `activity.attribute_changes` will return a map containing:

```json
{
    "attributes": { "name": "updated name", "text": "Lorem" },
    "old": { "name": "original name", "text": "Lorem" }
}
```

Pretty cool, right?

Now, what happens when you call delete?

```rust
app.models::<NewsItem>(&mut database).delete(&news_item)?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let activity = activities.last().unwrap();

assert_eq!(activity.description, "deleted");
assert_eq!(activity.attribute_changes, serde_json::json!({
    "old": {"name": "updated name", "text": "Lorem"}
}).as_object().unwrap().clone());
```

## Customizing the events being logged

By default the package will log the `created`, `updated`, `deleted` events. You can modify this behavior by overriding `events_to_be_recorded()` on a model.

```rust
impl ActivityModel for NewsItem {
    fn events_to_be_recorded(&self) -> Vec<String> {
        vec!["deleted".into()]
    }
}
```

Alternatively, exclude an event by returning the remaining event names:

```rust
impl ActivityModel for NewsItem {
    fn events_to_be_recorded(&self) -> Vec<String> {
        vec!["updated".into(), "deleted".into(), "restored".into()]
    }
}
```

Include `retrieved` to log model lookups, or use `record_event` for custom lifecycle events.

## Customizing the description

By default the package will log `created`, `updated`, `deleted` in the description of the activity. You can modify this text by providing a callback to the `set_description_for_event()` method on the `LogOptions` class.

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
            .set_description_for_event(|event_name| format!("This model has been {event_name}"))
    }
}
```

Let's see what happens now:

```rust
let mut news_item = NewsItem {
    id: None,
    name: "original name".into(),
    text: "Lorem".into(),
};
app.models::<NewsItem>(&mut database).save(&mut news_item)?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let activity = activities.last().unwrap();

assert_eq!(activity.description, "This model has been created");
```

## Customizing the log name

You can pass a string to `use_log_name()` to make the model use a different log name than the default.

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().use_log_name("system")
    }
}
```

## Skipping logging when only certain attributes change

If your model contains attributes whose changes alone should not trigger an activity log, you can use `dont_log_if_attributes_changed_only()`.

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
            .log_only(["name", "text"])
            .dont_log_if_attributes_changed_only(["text"])
    }
}
```

Changing only `text` will not trigger an activity log. If both `name` and `text` change, the activity will still be logged (and both attributes will appear in the changes).

By default the `updated_at` attribute is _not_ ignored and will still trigger logging. You can add the `updated_at` attribute to `dont_log_if_attributes_changed_only()` to override this behavior.

## Logging only the changed attributes

If you do not want to log every attribute passed into `log_only()`, but only those that have actually changed after the update, you can call `log_only_dirty()`.

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().log_only(["name", "text"]).log_only_dirty()
    }
}
```

Changing only `name` means only the `name` attribute will be logged in the activity, and `text` will be left out.

## Logging directly related model attributes

If you would like to log an attribute of a directly related model, you may use dot notation to log an attribute of the model's relationship.

```rust
use spatie_activitylog::{ActivityModel, LogOptions, Model};
use spatie_laravel_contracts::orm::Relation;

impl Model for NewsItem {
    const TABLE: &'static str = "news_items";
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

Register the related `User` model with the framework's model registry. The package loads the related attributes and applies their casts.

## Logging only a specific JSON attribute sub-key

If you would like to log only the changes to specific sub-keys of a JSON column, you can use arrow notation in `log_only()`.

```rust
use spatie_activitylog::{ActivityModel, LogOptions, Model};
use spatie_laravel_contracts::orm::{AttributeCast, Cast};

impl Model for NewsItem {
    const TABLE: &'static str = "news_items";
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

Only the specified sub-keys will be logged. Other keys inside `preferences` will be left out.

Here's an example:

```rust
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
```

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

Calling `dont_log_empty_changes()` prevents the package from storing empty logs. Empty logs can occur when you're tracking specific attributes but none of them actually changed in a given update.

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
            .log_only(["text"])
            .log_only_dirty()
            .dont_log_empty_changes()
    }
}
```

## Excluding attributes from the log output

If you use wildcard logging but want to exclude certain attributes from appearing in the logged output, use `log_except()`:

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().log_all().log_except(["password", "remember_token"])
    }
}
```

The `password` and `remember_token` attributes will never appear in the logged changes.

Note: `log_except()` removes attributes from the log output. This is different from `dont_log_if_attributes_changed_only()` which prevents the entire activity from being created when only the specified attributes changed.

## Using the CausesActivity trait

To retrieve activities caused by a model, use `ActivityQuery::caused_by` with its `ModelRef`. No extra model trait is needed.

You can retrieve all the current user's activities like this:

```rust
use spatie_laravel_contracts::{Runtime, orm::Authentication, resolve};
let auth = resolve::<Authentication>(app.container())?;
let user = auth.user("web", None).unwrap();
let activities = logger.query(&database, &ActivityQuery::default().caused_by(user))?;
```

## Using the HasActivity trait

Models that both cause and log activities only need `ActivityModel`. Query `ActivityQuery::for_subject` for their subject activities, or `ActivityQuery::caused_by` for their causer activities. The Rust API doesn't need a separate combined trait.

```rust
use spatie_activitylog::{ActivityModel, LogOptions, Model};
impl ActivityModel for User {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().log_fillable()
    }
}
```

## Using the ActivityEvent enum

The built-in event names are `created`, `updated`, `deleted` and `restored`. You can use strings directly, or define an enum for your application:

```rust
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

You can use this enum when querying activities or when manually logging:

```rust
let activities = logger.query(&database,
    &ActivityQuery::default().for_event(ActivityEvent::Created))?;

logger.activity(&mut database).event(ActivityEvent::Updated).log("...")?;
```

All event methods accept strings, so custom event names still work.

## Logging restored events

For soft-deleted models, use the framework's `soft_delete` and `restore` methods. Restoring automatically logs `restored`; the internal update does not create an extra activity. Implement `deleted_at_column` if the model uses a different column name.

## Querying activity

The `ActivityQuery` type provides several query scopes for filtering activities:

```rust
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
```

The `in_log` filter is documented in [using multiple logs](using-multiple-logs.md).

<a id="disabling-logging-on-demand"></a>

## Disabling logging on demand

You can disable logging for a specific model instance by returning its state from `activity_logging_enabled()`. This only affects that instance, not other models. To disable all logging globally, see [disabling logging](disabling-logging.md).

Use a Serde-skipped field so the state isn't stored as a database column:

```rust
#[derive(serde::Serialize, serde::Deserialize)]
struct NewsItem {
    id: Option<i64>,
    name: String,
    text: String,
    #[serde(skip)]
    logging_disabled: bool,
}

impl ActivityModel for NewsItem {
    fn activity_logging_enabled(&self) -> bool { !self.logging_disabled }
}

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
```

### Enable logging again

Set `news_item.logging_disabled = false` to re-enable logging for that instance.

```rust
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

news_item.logging_disabled = false;
news_item.name = "The new name is logged".into();
app.models::<NewsItem>(&mut database).save(&mut news_item)?;
```

## Tap Activity before logged from event

In addition to the `tap()` method on `PendingActivityLog`, you can use the `before_activity_logged()` method on your model. This allows you to fill properties and add custom fields before the activity is saved.

```rust
impl ActivityModel for NewsItem {
    fn before_activity_logged(&self, activity: &mut Activity, event: &str) -> Result<()> {
        activity.description = format!("activity.logs.message.{event}");
        Ok(())
    }
}
```

## Logging on Pivot Models

Sometimes you want to log changes on your pivot model, for example if it contains additional data.
A pivot table without a primary key column can't be used for activity subjects.
To solve this, add a primary key column `id` to your pivot table and implement `Model` and `ActivityModel`:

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

Register its observer with `ActivitylogServiceProvider::observe`. After these changes, you can log activities on your pivot models as expected.
