---
title: Before logging hook
weight: 8
---

You can register callbacks that run on every activity right before it is saved. This is useful for enriching activities with extra data without creating a custom Activity model.

## Registering a callback

Call `before_logging()` on the scoped logger for the current request:

```rust
use std::sync::Arc;

logger.before_logging(Arc::new(|activity| {
    activity.properties.insert("ip".into(), "127.0.0.1".into());
    Ok(())
}));
```

Use your request's IP address in place of the example value. Every activity (both manual calls and automatic model event logging) will now include the IP address in its properties.

## Multiple callbacks

You can register multiple callbacks. They run in the order they were registered:

```rust
logger.before_logging(Arc::new(|activity| {
    activity.properties.insert("ip".into(), "127.0.0.1".into());
    Ok(())
}));
logger.before_logging(Arc::new(|activity| {
    activity.properties.insert("user_agent".into(), "My app".into());
    Ok(())
}));
```

## Example: batch UUID

If you need to group related activities together (for example, all activities from a single request), you can use the hook to assign a shared identifier:

**1. Add the column:**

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
database.migrate(&[&migration])?;
database.create_index("activity_log", &["batch_uuid"])?;
```

**2. Register the hook:**

```rust
use uuid::Uuid;

let batch_uuid = Uuid::new_v4().to_string();
logger.before_logging(Arc::new(move |activity| {
    activity.extra.insert("batch_uuid".into(), batch_uuid.clone().into());
    Ok(())
}));
```

Add the `uuid` crate with its `v4` feature to generate the UUID. All activities logged during the request will share the same `batch_uuid`.
