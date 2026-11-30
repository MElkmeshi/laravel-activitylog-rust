---
title: Before logging hook
weight: 8
---

Register ordered callbacks with `logger.before_logging(Arc::new(callback))`. Each receives
`&mut ActivityDraft` and returns `spatie_activitylog::Result<()>`. They affect this logger
and its clones, not separately resolved loggers. `clear_before_logging_callbacks()` removes
them. `tap` changes just one pending activity.

For automatic model logging, implement `ActivityModel::before_activity_logged`. It receives
the native model and event name. The model hook runs before logger hooks. Placeholders are
resolved before either hook; changing properties does not rewrite the description later.
Hooks run once before buffering or transaction deferral. A failure prevents the insert.

Add columns using an application migration, for example
`tx.schema().alter("activity_log", |t| { t.string("batch_uuid").nullable(); }).await?`.
Fill `draft.extra` with matching JSON values. Reserved activity fields cannot be overwritten
through `extra`. Use the draft's typed fields to change the description, causer or timestamps.
Read custom columns with native queries or an application model.
