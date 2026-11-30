# Integration inventory

Private integration with the published `laravel-rust = 0.1.0`. This does not claim full
PHP package parity. The bundled stand-in and its integration contracts are removed.

| Behavior | Real integration |
|---|---|
| Activity storage | Native `Activity` model, SQL query builder and SQLite |
| Installation | Native service provider, migration registry and migrator |
| Model lifecycle | Real `Created<M>`, `Updated<M>` and `Deleted<M>` events |
| Changes | Native model metadata and `Changes<M>` old values |
| Selection | Explicit/all columns, exclusions, dirty/empty suppression, JSON subkeys |
| Identity | Native model morph/key metadata; integer/UUID/string keys stored as text |
| Manual logging | Async fluent builder, properties, event, placeholders, anonymous causer |
| Hooks | Mutable `ActivityDraft`, model hook then ordered logger hooks |
| Queries | Native SQL filters, ID ordering and pagination |
| Transactions | Native transactions, savepoints and `db::after_commit` |
| Separate audit database | Named native connection, deferred after source commit; not atomic |
| Cleanup | Native console command, positive days, log filter, production `--force` |
| Buffering | Explicit owned buffer, transactional flush and retry; no automatic lifecycle flush |
| Queue integration | Real database queue job and worker exercise model events in tests |

## Unsupported or changed

The framework has no soft-delete/restored/retrieved lifecycle, runtime fillable/guarded
metadata, scoped services or termination hooks. The package does not emulate these.
Automatic buffering is rejected; request-owned manual buffers require explicit flush.
Authentication is request-typed: supply the actual causer model or identity explicitly.
Observer listeners resolve fresh loggers and do not inherit state from another logger.
Application-specific request audit policy belongs in model hooks or explicitly registered
native listeners. Automatic current-user attribution is not provided.

Dynamic model registries, automatic relationship lookup, custom runtime casts, unsaved
nullable identities, and stand-in action/adapter traits are removed. Load related models
with native typed queries. Override both current and old snapshots for formatted or
related values. `log_all` reads database metadata, including Serde-hidden columns; prefer
explicit selection for sensitive models.

Only SQLite is exercised. Cross-database writes and in-memory buffers do not provide
exactly-once delivery or crash recovery. Use an application outbox when those are required.

See [upgrading](docs/upgrading.md) for API changes and
[testing](docs/testing.md) for the real-framework checks.
