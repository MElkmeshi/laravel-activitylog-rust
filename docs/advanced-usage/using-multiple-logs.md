---
title: Using multiple logs
weight: 5
---

## The default log

Without specifying a log name, activities will be logged on the default log.

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let activity = logger.activity(&mut database).log("hi")?.unwrap();
assert_eq!(activity.log_name.as_deref(), Some("default"));
# Ok(())
# }
```

You can specify the name of the default log in the `default_log_name` config key.

## Specifying a log

Use `in_log` to specify the log on which an activity must be logged:

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let activity = logger.activity(&mut database).in_log("other-log").log("hi")?.unwrap();
assert_eq!(activity.log_name.as_deref(), Some("other-log"));
# Ok(())
# }
```

## Specifying a log for each model

By default, models use `default_log_name` from the config. To customize the log's name for a model, call `use_log_name` when configuring `LogOptions`:

```rust
use spatie_activitylog::LogOptions;

let options = LogOptions::defaults().use_log_name("custom_log_name_for_this_model");
# assert_eq!(options.log_name.as_deref(), Some("custom_log_name_for_this_model"));
```

Return these options from the model's `get_activitylog_options` method.

## Using a backed enum as log name

Implement `From<LogName> for String` to pass your enum wherever a log name is accepted:

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
enum LogName { Orders, Auth }

impl From<LogName> for String {
    fn from(log: LogName) -> Self {
        match log {
            LogName::Orders => "orders".into(),
            LogName::Auth => "auth".into(),
        }
    }
}

# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let activity = logger.activity(&mut database).in_log(LogName::Orders).log("hi")?.unwrap();
assert_eq!(activity.log_name.as_deref(), Some("orders"));

let query = ActivityQuery::default().in_log([LogName::Orders, LogName::Auth]);
# assert_eq!(logger.query(&database, &query)?.len(), 1);
# Ok(())
# }
```

This also works in `LogOptions::use_log_name`. The stored log name is always read back as a string. Convert it to your enum when your application needs one.

## Retrieving activity

Use `ActivityQuery::in_log` to retrieve activities from one or more logs:

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let activities = logger.query(&database, &ActivityQuery::default().in_log(["other-log"]))?;
let both_logs = logger.query(&database,
    &ActivityQuery::default().in_log(["default", "other-log"]))?;
# assert!(activities.is_empty());
# assert!(both_logs.is_empty());
# Ok(())
# }
```
