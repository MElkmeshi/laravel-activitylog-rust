---
title: Before logging hook
weight: 8
---

You can register callbacks that run on every activity right before it is saved. This is useful for enriching activities with extra data without creating a custom activity type.

## Registering a callback

Call `before_logging` on the scoped logger, typically in your service provider:

```rust
use std::sync::Arc;
# use spatie_activitylog::ActivityLog;
# let logger = ActivityLog::default();

logger.before_logging(Arc::new(|activity| {
    activity.properties.insert("ip".into(), "127.0.0.1".into());
    Ok(())
}));
```

Use your request's IP address in place of the example value. Every activity from this logger, both manual calls and automatic model events, will now include it in its properties.

## Multiple callbacks

You can register multiple callbacks. They run in the order they were registered:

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

## Example: batch UUID

If you need to group related activities together, use the hook to assign a shared identifier.

**1. Add the column:**

```rust
use spatie_activitylog::ActivityMigration;
use spatie_laravel_contracts::database::{Column, ColumnType};

let migration = ActivityMigration {
    extra_columns: vec![Column {
        name: "batch_uuid".into(),
        kind: ColumnType::Text,
        nullable: true,
    }],
    ..ActivityMigration::default()
};
# assert_eq!(migration.extra_columns[0].name, "batch_uuid");
```

**2. Register the hook:**

```rust
# use std::sync::Arc;
# use spatie_activitylog::ActivityLog;
# let logger = ActivityLog::default();
let batch_uuid = "550e8400-e29b-41d4-a716-446655440000".to_owned();
logger.before_logging(Arc::new(move |activity| {
    activity.extra.insert("batch_uuid".into(), batch_uuid.clone().into());
    Ok(())
}));
```

Generate a fresh UUID for each request. All activities logged during that request will share the same `batch_uuid`.
