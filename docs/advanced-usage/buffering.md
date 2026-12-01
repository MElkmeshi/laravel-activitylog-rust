---
title: Buffering activities
weight: 3
---

Immediate writes are the default and are recommended for automatic observers.
The provider rejects globally enabled buffering because transient observers cannot
own a buffer's flush lifecycle.

- Construct an explicitly owned `ActivityLog` with buffering enabled for the request or job.
- Clone that logger to share its buffer.
- Call `logger.flush().await?` before dropping it, including when a request or job fails.
  The package does not flush from `Drop`.

```rust
# use laravel::{Application, testing::MakesConsoleRequests};
use spatie_activitylog::{Activity, ActivityLog, BufferConfig, Config};
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let directory = tempfile::tempdir()?;
# let app = Application::configure().for_testing(directory.path())
#     .with_env("DB_CONNECTION", "sqlite").with_env("DATABASE_URL", "sqlite::memory:")
#     .with_providers(|providers| { providers.add(spatie_activitylog::service_provider()); }).create();
# app.command("migrate --force --no-interaction").await.assert_successful();
# app.scope(async || -> laravel::Result<()> {
let logger = ActivityLog::new(Config {
    buffer: BufferConfig { enabled: true },
    ..Config::default()
});
logger.activity().log("Imported article").await?;
assert_eq!(logger.pending_count(), 1);
assert_eq!(Activity::query().count().await?, 0);

assert_eq!(logger.flush().await?, 1);
assert_eq!(Activity::query().count().await?, 1);
assert_eq!(logger.flush().await?, 0);
# Ok(())
# }).await?;
# Ok(())
# }
```

Activities enter the buffer through the native `db::after_commit`. Source rollback discards
them. Hooks run at logging time, once. `log().await` returns `None` until the activity is
persisted; query after flushing to retrieve its ID.

A flush writes pending records in one native database transaction, in logging order.
A failed flush rolls back the batch and keeps pending entries for retry. A second successful
flush returns zero. Concurrent flush calls are serialized. Records with custom columns can
be mixed with records that omit them.

A flush requested inside a source transaction is deferred until commit and returns zero
immediately. Rollback cancels that flush request without removing existing pending records.
Destination configuration is immutable for the lifetime of a buffer.

The buffer is in memory, not a durable queue. Process failure can lose entries. Cancellation
at the moment a flush commits can leave an uncertain result; inspect the database before
retrying. No exactly-once guarantee is made. Use an application outbox when that matters.
