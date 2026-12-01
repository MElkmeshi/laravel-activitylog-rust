---
title: Cleaning up the log
weight: 2
---

The provider registers the native console command `activitylog:clean`.
Run it through your application binary, optionally with a log name and `--days=30`.
Without `--days`, it uses `Config.clean_after_days` (365 by default).

The command rejects zero, negative, nonnumeric and overflowing day counts. In production,
it refuses deletion unless `--force` is present. It prints the number of deleted records.

- Call `logger.clean(days, Some("security")).await?` for a named log, or pass `None` for all logs.
- Handle `Error::InvalidRetention` for zero days and `Error::RetentionOutOfRange` for
  periods outside the supported date range.
- Authorize deletion before calling this direct API; it has no production prompt.
- Only records strictly older than now minus the specified number of 24-hour days
  are deleted. An activity exactly at the cutoff survives.

```rust
# use laravel::{Application, testing::MakesConsoleRequests};
use spatie_activitylog::ActivityLog;
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let directory = tempfile::tempdir()?;
# let app = Application::configure().for_testing(directory.path())
#     .with_env("DB_CONNECTION", "sqlite").with_env("DATABASE_URL", "sqlite::memory:")
#     .with_providers(|providers| { providers.add(spatie_activitylog::service_provider()); }).create();
# app.command("migrate --force --no-interaction").await.assert_successful();
# app.scope(async || -> laravel::Result<()> {
let logger = ActivityLog::default();
logger.activity()
    .in_log("security")
    .created_at("2000-01-01T00:00:00Z".parse()?)
    .log("Expired sign-in")
    .await?;

let deleted = logger.clean(30, Some("security")).await?;
assert_eq!(deleted, 1);
# Ok(())
# }).await?;
# Ok(())
# }
```

Cleanup uses the configured table and connection. A null log name is included when
cleaning all logs, but is not selected by a named-log filter.

An application activity model can override `ActivityRecord::clean_activities` to apply
its own retention policy. The command and direct API both use that policy. See
[custom activity models](../advanced-usage/customizing-actions.md).
