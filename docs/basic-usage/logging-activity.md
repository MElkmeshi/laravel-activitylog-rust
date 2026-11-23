---
title: Logging activity
weight: 1
---

This is the most basic way to log activity:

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

You can retrieve the activity using `ActivityQuery`:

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

## Setting a subject

You can specify on which object the activity is performed by using `performed_on`:

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, ModelRef, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let article = ModelRef { kind: "article".into(), id: 42.into() };
let activity = logger.activity(&mut database)
    .performed_on(article.clone())
    .log("edited")?.unwrap();

assert_eq!(activity.subject, Some(article));
# Ok(())
# }
```

The `performed_on` method has a shorter alias, `on`. Use `performed_on_model(&article)` to pass a model instead of a reference. With registered models, `logger.subject_from_database(&activity, &database)` loads its attributes.

## Setting a causer

You can set who or what caused the activity by using `caused_by`:

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, ModelRef, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
# let article = ModelRef { kind: "article".into(), id: 42.into() };
let user = ModelRef { kind: "user".into(), id: 7.into() };
let activity = logger.activity(&mut database)
    .caused_by(user.clone())?
    .performed_on(article)
    .log("edited")?.unwrap();

assert_eq!(activity.causer, Some(user));
# Ok(())
# }
```

The `caused_by` method has a shorter alias, `by`. Use `caused_by_model(&user)` to pass a model, or pass its ID to resolve it through the configured auth guard.

If you're not using `caused_by`, the configured logger uses the user who is logged in when `log` is called, not when the logger is created. Calling `tap` resolves the default causer before its callback runs. Use `caused_by` to keep a specific causer if authentication changes before logging.

If you don't want to associate a causer, use `caused_by_anonymous` or its shorter alias, `by_anonymous`.

## Setting custom properties

You can add arbitrary metadata to an activity by using `with_properties`. This is separate from `attribute_changes`, which stores old/new model values when [logging model events](../advanced-usage/logging-model-events.md).

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let activity = logger.activity(&mut database)
    .with_properties(serde_json::json!({"key": "value"}).as_object().unwrap().clone())
    .log("edited")?.unwrap();

assert_eq!(activity.get_property("key"), Some(&serde_json::json!("value")));
# Ok(())
# }
```

Use `with_property("key", "value")` to add a single property. To filter by a property, query activities and compare `get_property("key")` with the value you need.

## Setting custom created date

You can set a custom `created_at` date using Unix seconds:

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let activity = logger.activity(&mut database)
    .created_at(logger.now() - 10 * 86_400)
    .log("created")?.unwrap();
# assert!(activity.created_at.is_some());
# Ok(())
# }
```

## Setting custom event

You can set a custom activity `event` by using `event`:

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let activity = logger.activity(&mut database)
    .event("verified")
    .log("The user has verified the content model.")?.unwrap();
# assert_eq!(activity.event.as_deref(), Some("verified"));
# Ok(())
# }
```

## Tap Activity before logged

You can use `tap` to fill properties and add custom fields before the activity is saved. Add custom columns to `ActivityMigration::extra_columns` first.

The causer is available inside the callback, and changes to it are preserved when the activity is logged.

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, Result};
# use spatie_laravel_contracts::database::{Column, ColumnType};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration { extra_columns: vec![Column { name: "my_custom_field".into(), kind: ColumnType::Text, nullable: true }], ..ActivityMigration::default() }])?;
# let logger = ActivityLog::default();
let activity = logger.activity(&mut database)
    .tap(|activity| {
        activity.extra.insert("my_custom_field".into(), "my special value".into());
        Ok(())
    })?
    .log("edited")?.unwrap();

assert_eq!(activity.extra["my_custom_field"], "my special value");
# Ok(())
# }
```
