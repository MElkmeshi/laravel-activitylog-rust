---
title: Logging model events
weight: 1
---

- Define a native model with `#[model]`.
- Implement `ActivityModel` and select safe columns through `LogOptions`.
- Register `observe::<YourModel>` once with the application's event dispatcher.
- Create, update or delete models through the ORM to record their lifecycle events.

```rust
use laravel::{Application, model::{model, create, update}};
use spatie_activitylog::{Activity, ActivityModel, service_provider, observe, LogOptions};
# use laravel::testing::MakesConsoleRequests;

#[model]
pub struct Article {
    pub id: i64,
    pub title: String,
    pub text: String,
}

impl ActivityModel for Article {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
            .log_only(["title", "text"])
            .log_only_dirty()
            .dont_log_empty_changes()
    }
}

# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let directory = tempfile::tempdir()?;
let app = Application::configure()
    .for_testing(directory.path())
#     .with_env("DB_CONNECTION", "sqlite").with_env("DATABASE_URL", "sqlite::memory:")
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_events(|events, _| { observe::<Article>(events); })
    .create();
# app.command("migrate --force --no-interaction").await.assert_successful();
# app.scope(async || -> laravel::Result<()> {
# laravel::db::default_connection()?.schema().create("articles", |table| {
#     table.id();
#     table.string("title");
#     table.text("text");
# }).await?;

let mut article = create!(Article { title: "Draft", text: "Article text" }).await?;
update!(article { title: "Published" }).await?;
article.delete().await?;

let activities = Activity::query().order_by(Activity::id).get().await?;
assert_eq!(activities.len(), 3);
assert_eq!(activities[1].attribute_changes["old"]["title"], "Draft");
assert_eq!(activities[1].attribute_changes["attributes"]["title"], "Published");
# Ok(())
# }).await?;
# Ok(())
# }
```

Register each model once. Ordinary native `create!`, `update!`, `delete` and `destroy`
operations dispatch `Created<M>`, `Updated<M>` and `Deleted<M>` events. The package listens
inside the write's transaction.

A create records selected new values under `attributes`. Updates use the native `Changes<M>`
old values, under `old`, and new values under `attributes`. Deletes record the last values
under `old`. A no-op native update emits no event. The tests create, update and delete real
SQLite rows, including an update from a durable queue job run by `queue:work`.

`events_to_be_recorded()` can restrict logging to a subset of the three native events.
`activity_logging_enabled()` can reject a particular model's events.
`before_activity_logged(&self, &mut ActivityDraft, event)` can redact or enrich the activity.

Native bulk query writes and `model::without_events` do not emit model lifecycle events,
so they are not observed. Raw SQL is not observed either. An observer failure is returned
to the caller. Outside an explicit transaction, a model write may already be committed;
wrap model writes in a transaction when the audit must succeed atomically.

There are no native `retrieved`, soft-delete or `restored` events in version 0.1.0.
The package does not invent them. Log custom application events explicitly if needed.

Related data is loaded with native typed relations by application code. Provide it through
`activity_snapshot` if it belongs in the log. If you format values or derive related fields,
also implement `activity_old_snapshot(&Changes<Self>)` to supply their previous values.
The default reconstructs old database columns, not arbitrary accessor logic.
