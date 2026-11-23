---
title: Introduction
weight: 1
---

The `spatie-activitylog` package provides easy to use functions to log the activities of the users of your app. It can also automatically log model events. All activity will be stored in the `activity_log` table.

Here's a little demo of how you can use it:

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

You can retrieve all activity using `ActivityQuery`.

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

Here's a more advanced example:

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, ModelRef, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let article = ModelRef { kind: "article".into(), id: 42.into() };
let user = ModelRef { kind: "user".into(), id: 7.into() };
let activity = logger.activity(&mut database)
    .performed_on(article.clone())
    .caused_by(user.clone())?
    .with_property("customProperty", "customValue")
    .log("Look mum, I logged something")?.unwrap();

assert_eq!(activity.subject, Some(article));
assert_eq!(activity.causer, Some(user));
assert_eq!(activity.get_property("customProperty"), Some(&serde_json::json!("customValue")));
assert_eq!(activity.description, "Look mum, I logged something");
# Ok(())
# }
```

When [logging model events](advanced-usage/logging-model-events.md), saving a changed model records an `updated` activity. Its `attribute_changes` contains the new and old values:

```json
{
    "attributes": { "name": "updated name", "text": "Lorem" },
    "old": { "name": "original name", "text": "Lorem" }
}
```

## We have badges!

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=flat-square)](https://opensource.org/license/mit)
