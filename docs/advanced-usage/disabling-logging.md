---
title: Disabling logging
weight: 6
---

You can disable all logging for the current request by calling `disable_logging`:

```rust
use spatie_activitylog::ActivityLog;
# let logger = ActivityLog::default();
logger.disable_logging();
# assert!(!logger.is_enabled());
```

If you want to enable logging again, call `logger.enable_logging()`.

## Without logging

If you want to run a block of code without any logging, use `without_logging`:

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
logger.without_logging(|| -> Result<()> {
    assert!(logger.activity(&mut database).log("not saved")?.is_none());
    Ok(())
})?;
assert!(logger.is_enabled());
# Ok(())
# }
```

Both model events and explicit logging calls are disabled inside the block. The previous state is restored afterwards, including when the block returns an error or unwinds.

To disable logging for a specific model instance instead, see [per-model disabling](logging-model-events.md#disabling-logging-on-demand).
