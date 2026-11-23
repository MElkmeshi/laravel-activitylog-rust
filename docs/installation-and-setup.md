---
title: Installation and Setup
weight: 4
---

Add the package to your application's `Cargo.toml`:

```toml
[dependencies]
spatie-activitylog = { path = "../laravel-activitylog-rust" }
```

Register the service provider when booting your application:

```rust
use spatie_activitylog::ActivitylogServiceProvider;
use spatie_laravel_standin::{Application, JsonConfig};
# fn main() -> spatie_activitylog::Result<()> {
let app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider])?;
# let _ = app;
# Ok(())
# }
```

Create the `activity_log` table by running the migration on your database connection:

```rust
use spatie_activitylog::{ActivityMigration, Database};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> spatie_activitylog::Result<()> {
# let mut database = SqliteDatabase::memory()?;
database.migrate(&[&ActivityMigration::default()])?;
# Ok(())
# }
```

The default migration supports integer and string model IDs, including UUIDs.

Configuration lives under the `activitylog` key. The provider fills in any missing values with these defaults:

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

Resolve `ActivityLog` from the container to use the configured logger. Bind `DatabaseFactory` to a closure opening your database connection so the clean command and buffer can use it:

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

Set `default_auth_driver` to select a guard, or leave it unset to use `auth.defaults.guard`. Set `auth.guards.<guard>.model` to the registered model's morph name. `Authentication::login` supplies the current user for that guard.

To customize the activity's fields or persistence, see [customizing actions](advanced-usage/customizing-actions.md) and the [before logging hook](advanced-usage/before-logging-hook.md).

## Custom table name or database connection

Set `table_name` and use the same name in the migration:

```rust
use spatie_activitylog::{ActivityMigration, Config};

let config = Config {
    table_name: "my_custom_activity_log".into(),
    database_connection: Some("audit".into()),
    ..Config::default()
};
let migration = ActivityMigration {
    table: config.table_name.clone(),
    ..ActivityMigration::default()
};
# assert_eq!(migration.table, "my_custom_activity_log");
```

Register the `audit` connection's factory with `Connections::register`, and apply the migration to that database. Manual logging, model events, buffer flushing and cleanup will use it.

### Database transactions

Use `Database::transaction` on the subject's connection. Without buffering, activities on the same connection as their subject are rolled back together.

When using a different connection or [buffering activities](advanced-usage/buffering.md), the package waits until the subject's outer transaction commits. If it rolls back, the activities are discarded. These activities have no ID until they are saved, after commit or the next buffer flush.

Writes to separate databases are not atomic. If saving an activity fails after commit, the subject's changes remain saved.
