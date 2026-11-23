---
title: Using placeholders
weight: 4
---

When logging an activity you may use placeholders that start with `:subject`, `:causer`, or `:properties`. These placeholders will be replaced with values from the given subject, causer, or properties.

Here's an example:

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, ModelRef, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
# let article = ModelRef { kind: "article".into(), id: 3.into() };
# let user = ModelRef { kind: "user".into(), id: 7.into() };
let subject_attributes = serde_json::json!({"name": "article name"}).as_object().unwrap().clone();
let causer_attributes = serde_json::json!({"name": "user name"}).as_object().unwrap().clone();
let activity = logger.activity(&mut database)
    .performed_on(article)
    .caused_by(user)?
    .subject_attributes(subject_attributes)
    .causer_attributes(causer_attributes)
    .with_property("application", "awesome")
    .log("The subject name is :subject.name, the causer name is :causer.name and the app is :properties.application")?
    .unwrap();

assert_eq!(activity.description,
    "The subject name is article name, the causer name is user name and the app is awesome");
# Ok(())
# }
```

The configured logger loads registered model attributes automatically. You only need `subject_attributes` and `causer_attributes` when supplying values yourself.
