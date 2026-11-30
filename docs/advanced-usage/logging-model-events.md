---
title: Logging model events
weight: 1
---

Use the real model macro and opt in with `ActivityModel`. This registration compiles
against the framework's actual model and event APIs:

```rust
use laravel::{Application, model::model};
use spatie_activitylog::{ActivityModel, ActivitylogServiceProvider, LogOptions};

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

let app = Application::configure()
    .replace_env(laravel::config::Env::default())
    .with_providers(|providers| { providers.add(ActivitylogServiceProvider); })
    .with_events(|events, _| { ActivitylogServiceProvider::observe::<Article>(events); })
    .create();
# let _ = app;
```

Register each model once. Ordinary native `create!`, `update!`, `delete` and `destroy`
operations dispatch `Created<M>`, `Updated<M>` and `Deleted<M>` events. The package listens
inside the write's transaction. It does not replace model persistence or implement a second ORM.
No separate `LoggedModels` repository is needed.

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
