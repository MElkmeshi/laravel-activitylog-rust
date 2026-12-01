---
title: Custom activity models
weight: 7
---

Select an application model with `service_provider_with_model::<Audit>()`. The model uses
the native `#[model]` macro and implements `ActivityRecord`. Resolve `ModelActivityLog<Audit>`
from the container and register `observe_with_model::<Article, Audit>(events)` for each subject.
The short `ActivityLog` name selects the package's standard `Activity` model.

- `ActivityRecord::insert_activity(config, draft)` inserts using your model's native
  `create!` or typed create builder and returns its integer ID. Map the draft fields to
  your columns, add tenant values, and let native casts and model events run.
- Override `ActivityRecord::clean_activities(config, cutoff, log)` for a custom retention
  policy. Both `logger.clean` and `activitylog:clean` call it. The default deletes rows
  strictly older than the cutoff on the configured table and connection.
- The provider takes table and connection defaults from `Audit::META`. Application
  `Config` overrides still run last. If your insertion uses a fixed model destination,
  keep those settings aligned with its metadata, or select the connection explicitly
  in your insertion. Queries, buffering transactions and cleanup use the final config.
- `logger.query(...)` returns your actual model, including custom columns. Its selected
  columns come from native metadata, not the package's standard activity projection.
- Supply an application migration for the custom table. The bundled migration still
  creates `activity_log`; it does not infer or create your model's schema.
- `ModelActivityLog::<Audit>::for_model(config)` constructs an explicitly owned logger
  using model table/connection defaults. Enable its buffer and call `flush` explicitly.
- Keep an integer `id`, `created_at` for cleanup, and the standard columns used by any
  `ActivityQuery` filters you call. An `updated_at` column is optional in your own model.

The integration test in `tests/custom_model.rs` is a complete executable example. It
uses a tenant activity model on a separate `audit` connection, writes an extra tenant
column, captures its native `Created<TenantActivity>` events with `event::fake`, and
verifies observers, typed reads and buffered flush use that destination. Its cleanup
policy protects other tenants' records through both the direct API and console command.

Use [hooks](before-logging-hook.md) for enrichment or redaction before persistence.
`draft.extra` supports application columns on the standard model's destination. A custom
model decides how to map extra values. Cross-database writes are not atomic.
