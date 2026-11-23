---
title: Logging activity
weight: 1
---

This is the most basic way to log activity:

```rust
let logger = ActivityLog::default();
logger.activity(&mut database).log("Look mum, I logged something")?;
```

You can retrieve the activity using `ActivityQuery`:

```rust
let activities = logger.query(&database, &ActivityQuery::default())?;
let last_activity = activities.last().unwrap();
assert_eq!(last_activity.description, "Look mum, I logged something");
```

## Setting a subject

You can specify on which object the activity is performed by using `performed_on`:

```rust
logger.activity(&mut database)
    .performed_on(some_content_model.clone())
    .log("edited")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let last_activity = activities.last().unwrap();

assert_eq!(last_activity.subject, Some(some_content_model));
```

The `performed_on` method has a shorter alias, `on`. Use `performed_on_model(&article)` to pass a model instead of a reference. With registered models, `logger.subject_from_database(&activity, &database)` loads its attributes.

## Setting a causer

You can set who or what caused the activity by using `caused_by`:

```rust
logger.activity(&mut database)
    .caused_by(user_model.clone())?
    .performed_on(some_content_model)
    .log("edited")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let last_activity = activities.last().unwrap();

assert_eq!(last_activity.causer, Some(user_model));
```

The `caused_by` method has a shorter alias, `by`. Use `caused_by_model(&user)` to pass a model, or pass its ID to resolve it through the configured auth guard.

If you're not using `caused_by()`, the package will automatically use the user who is logged in when `log()` is called, not when the logger is created. Calling `tap()` resolves the default causer before its callback runs. Use `caused_by()` to keep a specific causer if authentication changes before logging.

If you don't want to associate a model as causer of activity, you can use `caused_by_anonymous()` (or the shorter alias: `by_anonymous()`).

## Setting custom properties

You can add arbitrary metadata to an activity by using `with_properties()`. This is separate from `attribute_changes`, which the package uses to store old/new model attribute values when [logging model events](../advanced-usage/logging-model-events.md).

```rust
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
```

Use `with_property("key", "value")` to add a single property.

## Setting custom created date

You can set a custom activity `created_at` date time by using `created_at()` with Unix seconds.

```rust
logger.activity(&mut database)
    .caused_by(user_model)?
    .performed_on(some_content_model)
    .created_at(logger.now() - 10 * 86_400)
    .log("created")?;
```

## Setting custom event

You can set a custom activity `event` by using `event`:

```rust
logger.activity(&mut database)
    .caused_by(user_model)?
    .performed_on(some_content_model)
    .event("verified")
    .log("The user has verified the content model.")?;
```

## Tap Activity before logged

You can use the `tap()` method to fill properties and add custom fields before the activity is saved. Add custom columns to `ActivityMigration::extra_columns` first.

The causer is available inside the callback, and changes to it are preserved when the activity is logged.

```rust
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
```
