---
title: Cleaning up the log
weight: 2
---

After using the package for a while, you might have recorded a lot of activity. This package provides an `activitylog:clean` command to clean the log.

Running this command deletes all recorded activity older than the number of days specified in the `clean_after_days` config key.

```rust
# use std::sync::Arc;
# use spatie_activitylog::{ActivityMigration, ActivitylogServiceProvider, Database, DatabaseFactory, Result};
# use spatie_laravel_contracts::{Runtime, instance};
# use spatie_laravel_standin::{Application, JsonConfig, database::SqliteDatabase};
# fn main() -> Result<()> {
# let directory = tempfile::tempdir().unwrap();
# let path = directory.path().join("app.sqlite");
# SqliteDatabase::open(&path)?.migrate(&[&ActivityMigration::default()])?;
# let mut app = Application::boot(JsonConfig::default(), &[&ActivitylogServiceProvider])?;
# instance(app.container_mut(), DatabaseFactory(Arc::new(move || Ok(Box::new(SqliteDatabase::open(&path)?)))))?;
let output = app.run("activitylog:clean", &["--force".into()])?;
assert_eq!(output.exit_code, 0);
# Ok(())
# }
```

Use your application's scheduler to run the command daily. The `--force` flag is required in production to prevent accidental data loss.

## Define the log to clean

If you want to clean just one log, pass it as a command argument. This filters the activity's `log_name`.

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let deleted = logger.clean(&mut database, 365, Some("my_log_channel"))?;
# assert_eq!(deleted, 0);
# Ok(())
# }
```

The command equivalent is `app.run("activitylog:clean", &["my_log_channel".into(), "--force".into()])`.

## Overwrite the days to keep per call

Pass `--days=7` to keep seven days of activities for this run. You can also call `clean` directly:

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let deleted = logger.clean(&mut database, 7, None)?;
# assert_eq!(deleted, 0);
# Ok(())
# }
```

## MySQL: rebuild index and reclaim space after clean

If your database adapter uses MySQL, the table might still use more space than expected after cleaning. During maintenance, you can run:

```sql
OPTIMIZE TABLE activity_log;
```

To update MySQL's index statistics, use `ANALYZE TABLE activity_log`. These statements are database-specific and may lock read/write access. They do not apply to SQLite.
