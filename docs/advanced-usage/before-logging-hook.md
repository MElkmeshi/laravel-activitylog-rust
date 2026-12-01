---
title: Before logging hook
weight: 8
---

Register ordered callbacks with `logger.before_logging(callback)`. Each receives
`&mut ActivityDraft` and returns `spatie_activitylog::Result<()>`. They affect this logger
and its clones, not separately resolved loggers. `clear_before_logging_callbacks()` removes
them. `tap` changes just one pending activity.

For automatic model logging, implement `ActivityModel::before_activity_logged`. It receives
the native model and event name. The model hook runs before logger hooks. Placeholders are
resolved before either hook; changing properties does not rewrite the description later.
Hooks run once before buffering or transaction deferral. A failure prevents the insert.

```rust
# use laravel::{Application, testing::MakesConsoleRequests};
use spatie_activitylog::{Activity, ActivityLog, service_provider};
# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let directory = tempfile::tempdir()?;
# let app = Application::configure().for_testing(directory.path())
#     .with_env("DB_CONNECTION", "sqlite").with_env("DATABASE_URL", "sqlite::memory:")
#     .with_providers(|providers| { providers.add(service_provider()); }).create();
# app.command("migrate --force --no-interaction").await.assert_successful();
# app.scope(async || -> laravel::Result<()> {
let logger = ActivityLog::default();
logger.before_logging(|draft| {
    draft.properties.insert("reviewed".into(), true.into());
    Ok(())
});

let id = logger.activity().log("Published article").await?.unwrap();
let activity = Activity::find_or_fail(id).await?;
assert_eq!(activity.properties["reviewed"], true);
# Ok(())
# }).await?;
# Ok(())
# }
```

Add columns using an application migration, for example
`tx.schema().alter("activity_log", |t| { t.string("batch_uuid").nullable(); }).await?`.
Fill `draft.extra` with matching JSON values. Reserved activity fields cannot be overwritten
through `extra`. Use the draft's typed fields to change the description, causer or timestamps.
Read custom columns with native queries or an application model.
