---
title: Buffering activities
weight: 8
---

By default, each activity is saved to the database immediately with its own `INSERT` query. If your application logs many activities during a single request, this can result in a large number of queries.

When buffering is enabled, activities are collected in memory during the request and inserted in bulk when the request scope ends.

## When to use buffering

You should only enable buffering if your application logs a high volume of activities per request. For most applications that log just a handful of activities per request, the default behavior is perfectly fine.

Buffering is most useful when:

- You update many models in a single request, such as batch operations
- You have endpoints that trigger a large number of model events
- You want to reduce database load from activity logging

## Enabling the buffer

Set `activitylog.buffer.enabled` to `true` in your application config:

```rust
use spatie_laravel_contracts::Config as _;
use spatie_laravel_standin::JsonConfig;
# fn main() -> spatie_activitylog::Result<()> {
let mut config = JsonConfig::default();
config.set("activitylog.buffer.enabled", serde_json::json!(true))?;
# Ok(())
# }
```

Boot with `ActivitylogServiceProvider`, bind your `DatabaseFactory` and run requests or jobs inside `Application::scope`, as shown in [installation and setup](../installation-and-setup.md). Both automatic model events and manual calls will be buffered.

## How it works

When buffering is enabled:

1. Activities are collected in memory instead of being saved immediately.
2. At scope termination, activities with the same columns are inserted together, in logging order, within a transaction.
3. Each request or worker job gets a fresh scoped logger.

The provider flushes on successful completion, returned errors and unwinding panics. When the subject is in a [database transaction](../installation-and-setup.md#database-transactions), its activities enter the buffer only after commit.

## Things to be aware of

### No ID until flush

Buffered activities will not have a database ID. If you need the activity ID immediately after logging, do not enable buffering.

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, ActivityQuery, BufferConfig, Config, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
let logger = ActivityLog::new(Config {
    buffer: BufferConfig { enabled: true },
    ..Config::default()
});
let activity = logger.activity(&mut database).log("some activity")?.unwrap();
assert_eq!(activity.id, None);

logger.flush(&mut database)?;
let saved = logger.query(&database, &ActivityQuery::default())?;
assert!(saved[0].id.is_some());
# Ok(())
# }
```

Query saved activities to get their IDs. The value returned before flushing is a snapshot; flushing does not change it.

### Works with long-running workers

The logger is a scoped binding. `Application::scope` flushes its buffer before resetting scoped services, so activities do not leak into the next request. Use a separate scope for each request.

### Works with queues

Wrap each job in `Application::scope`. The provider flushes its buffer when that job finishes or fails. Command invocations already run in a scope.

See the [compatibility guide](../../PARITY.md#buffering-and-delivery) for retry behavior and process-termination limits.
