# Activitylog

The `spatie-activitylog` package provides easy to use functions to log the activities of the users of your app. It can also automatically log model events. All activity will be stored in the `activity_log` table.

Here's a little demo of how you can use it:

```rust
let logger = ActivityLog::default();
logger.activity(&mut database).log("Look mum, I logged something")?;
```

You can retrieve all activity using `ActivityQuery`.

```rust
let activities = logger.query(&database, &ActivityQuery::default())?;
```

Here's a more advanced example:

```rust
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
```

Here's an example on [event logging](docs/advanced-usage/logging-model-events.md).

```rust
news_item.name = "updated name".into();
app.models::<NewsItem>(&mut database).save(&mut news_item)?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let activity = activities.last().unwrap();

assert_eq!(activity.description, "updated");
assert_eq!(activity.subject.as_ref().unwrap().id, news_item.id.unwrap().into());
```

Calling `activity.attribute_changes` will return this map:

```json
{
    "attributes": { "name": "updated name", "text": "Lorem" },
    "old": { "name": "original name", "text": "Lorem" }
}
```

Start with [installation](docs/installation-and-setup.md), [logging activity](docs/basic-usage/logging-activity.md) or [logging model events](docs/advanced-usage/logging-model-events.md). See the [compatibility guide](PARITY.md) for differences from the PHP API.

Requires Rust 1.89 or higher. Run `./scripts/check` for formatting, strict Clippy, tests, executable documentation and dependency auditing.

The `framework/` directory contains the integration contracts and local test runtime. Both are included as path dependencies, so a fresh clone builds without a sibling checkout. Install `cargo-audit` with `cargo install cargo-audit --locked` before running the checks.
