---
title: Define causer for runtime
weight: 4
---

In many cases you may want to set the causer for a block of code, for example inside jobs where there's no logged-in user. Use `with_causer` or `default_causer` for this.

## Scoped causer

Pass a callback to `with_causer` to scope the causer to that block. The previous causer is automatically restored afterwards:

```rust
# use spatie_activitylog::{ActivityLog, ActivityMigration, Database, ModelRef, Result};
# use spatie_laravel_standin::database::SqliteDatabase;
# fn main() -> Result<()> {
# let mut database = SqliteDatabase::memory()?;
# database.migrate(&[&ActivityMigration::default()])?;
# let logger = ActivityLog::default();
let admin = ModelRef { kind: "user".into(), id: 7.into() };
logger.with_causer(Some(admin.clone()), || -> Result<()> {
    let activity = logger.activity(&mut database).log("updated product")?.unwrap();
    assert_eq!(activity.causer, Some(admin));
    Ok(())
})?;
# assert_eq!(logger.resolve_causer(None)?, None);
# Ok(())
# }
```

This works in jobs, CLI commands and seeders. Nested calls restore the previous causer, even when a callback returns an error or unwinds.

## Global causer

Use `default_causer` to set the causer for the rest of the request:

```rust
# use spatie_activitylog::{ActivityLog, ModelRef, Result};
# fn main() -> Result<()> {
# let logger = ActivityLog::default();
let admin = ModelRef { kind: "user".into(), id: 7.into() };
logger.default_causer(Some(admin.clone()));
assert_eq!(logger.resolve_causer(None)?, Some(admin));
# Ok(())
# }
```

Call `default_causer(None)` to clear the override and return to normal authentication.
