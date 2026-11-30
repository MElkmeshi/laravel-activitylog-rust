---
title: Upgrading
weight: 7
---

This is a breaking integration change. Replace dependencies on `spatie-laravel-contracts`
and `spatie-laravel-standin` with `laravel-rust = 0.1.0`. The bundled `framework/` directory
has been removed. Requires Rust 1.99 or newer.

- Use native `#[laravel::model::model]` models and framework migrations.
- Register the native service provider and model listeners at application boot.
- Logging, queries, cleanup and flushing are async and use the application's database.
  Do not pass a database adapter to these methods.
- `Activity` is a real ORM model. Its polymorphic type/ID fields are flat, IDs are text,
  JSON fields are `serde_json::Value`, and timestamps are native `Timestamp` values.
- Use explicit safe column selection. Native typed fill structures have no runtime
  fillable/guarded metadata. Those selection helpers have been removed.
- The framework has no soft deletes or retrieved/restored model events. Their stand-in
  equivalents and dynamic model/relationship registry have been removed, not recreated.
- Authentication needs an actual request and a concrete user model. Pass the authenticated
  model to `caused_by_model` or use an explicit `ModelRef`; there is no implicit auth resolver.
  The transient observer logger does not inherit overrides set on a separately resolved logger.
- Logger defaults, switches and hooks belong to an owned logger and its clones. The provider
  uses transient services, not a global singleton or simulated request container.
- There are no framework scoped bindings or termination hooks. Globally enabling buffering
  is rejected. Explicit buffers must be owned and flushed by the request/job. See
  [buffering](advanced-usage/buffering.md).
- Custom persistence/cleanup action traits have been removed. Use native database APIs,
  model hooks and logger hooks. Configure table/connection names for a different destination.

The SQLite driver's cached `SELECT *` metadata can panic after a live `ALTER TABLE` adds a
column. Package queries select the activity model's explicit columns to avoid this. When
running application queries across schema changes, select explicit columns or reconnect
before reusing prepared queries. This is a driver limitation, not a simulated database layer.

Back up existing tables before importing data. Do not run the create-table migration over
an existing table. Review nullable JSON, timestamp formats, custom columns and morph names,
then verify representative rows. Only SQLite has integration coverage; other engines are
not claimed to work without testing their migrations and query behavior.
