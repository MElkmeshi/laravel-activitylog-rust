# Activitylog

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

You can add a subject, a causer and custom properties to an activity. To track model changes, implement `ActivityModel` and register the model with `ActivitylogServiceProvider::observe`.

Start with [installation](docs/installation-and-setup.md), [logging activity](docs/basic-usage/logging-activity.md) or [logging model events](docs/advanced-usage/logging-model-events.md). See the [compatibility guide](PARITY.md) for differences from the PHP API.

Requires Rust 1.89 or higher. Run `./scripts/check` for formatting, strict Clippy, tests, executable documentation and dependency auditing.

The `framework/` directory contains the integration contracts and local test runtime. Both are included as path dependencies, so a fresh clone builds without a sibling checkout. Install `cargo-audit` with `cargo install cargo-audit --locked` before running the checks.
