# Compatibility inventory

Reference: `spatie/laravel-activitylog` main at
`fdcc5ee063cbf91114679336c4fbf92837196419` (v5).
This targets the current source, not v4 APIs removed upstream.

## Implemented package behavior

| PHP surface | Rust equivalent |
|---|---|
| `activity()`, pending logger, facade | `ActivityLog::activity`, consuming `PendingActivityLog`, scoped provider resolution |
| subject, causer, anonymous, event, properties, changes, time, log name | Fluent snake_case methods, typed references, JSON property maps and signed Unix seconds |
| `tap`, conditional builders, macros | `tap`, `when`, ordinary extension traits/functions instead of runtime method injection |
| user IDs and configured guard | Scoped `Authentication`, guard/model registration, scalar ID lookup, optional custom `CauserResolver` |
| default causer, temporary override, enable/disable | Request-local shared state and unwind-safe nested closures |
| placeholders | Subject/causer/property paths, cast attributes, nested JSON, array indices and unknown token preservation |
| model lifecycle events | Register `ActivityModel` once; ordinary framework `Models` save/find/query/delete/soft-delete/restore/custom events are observed automatically |
| log options | Fillable/unguarded/explicit union, wildcard, exclusions, dirty/empty suppression, ignored-only changes, raw values and descriptions |
| casts and accessors | Framework scalar/JSON/date/backed-enum/custom casts, accessor overrides, raw values retained separately |
| related attributes | Registry-backed belongs-to/has-many lookup, nested paths, normalized relationship names, related casts and soft-delete visibility |
| integer, UUID and other string IDs | Framework `Key`, keyed tables and model persistence; integer/text identity is preserved |
| unsaved subjects and causers | Borrowed typed model builders capture attributes/hooks and retain null IDs |
| before-logging callbacks and subject hook | Ordered fallible callbacks, run once before persistence or deferral |
| custom activity model/table/connection | Typed `Activity`, flattened custom columns, migration extensions, action traits and named connection factories |
| query scopes, relationships | SQL-backed `ActivityQuery`, subject/causer scopes and registry-backed loading with soft-delete policy |
| configurable actions | `LogActivityAction`, `CleanActivityLogAction` traits |
| cleanup command | Provider command, log/day options, count and production `--force` safeguard |
| buffering | Ordered bulk inserts, atomic flush/retry, timestamps captured before deferral and pending counts |
| request/worker termination | Provider flushes automatically through application scopes on success, errors and unwinding panics; commands use scopes automatically |
| transaction deferral | Savepoints, outer commit, rollback discard and automatic configured cross-connection routing for manual and observed logs |
| stored records | V5 polymorphic type/ID columns, nullable JSON collections and UTC SQL timestamps, table-specific migration names and indexes |

## Language adaptations

- Rust traits and typed provider registration replace PHP inheritance, magic
  methods, container facades and trait boot discovery. Registration happens once,
  not at every write. Direct database writes bypass model observation as raw PHP
  query writes do. `LoggedModels` remains optional for standalone applications.
- Executable closures cannot be serialized portably or safely as Rust code.
  Description callbacks clone in memory, but Serde serialization returns an error.
  Serialize callback-free options and recreate callbacks in the model definition.
- Deferred activities are owned snapshots, not shared mutable ORM instances.
  They do not acquire generated IDs in place after a flush. Query the persisted
  records to obtain IDs. Hooks still run once before snapshotting.
- Property collections use string-keyed JSON maps. Imported PHP JSON lists retain
  their values under numeric string keys; null/empty collections become empty
  maps. Nested JSON arrays stay arrays. Date formats use Jiff's strftime syntax;
  custom value objects use Serde or fallible custom casts rather than PHP objects.
- Methods use snake_case and return `Result` for fallible operations. Logging
  returns `Ok(None)` when disabled or suppressed. A consumed builder cannot leak
  its properties into the next activity. Runtime macros become extension traits.
- Subject and causer fields hold `ModelRef` values rather than live ORM objects.
  Replacing either identity clears its previous placeholder attributes. Replacing
  a typed subject also clears that model's before-logging hook. Anonymous causers
  do not retain attributes from a previously selected causer.
  The registry loads their attributes through `subject_from_database` and
  `causer_from_database`. Missing models return `None` without removing history.
  `include_soft_deleted_subjects` only changes subject visibility, not causers.
- Actions use traits, not inherited PHP classes. `Activity::extra` and migration
  columns replace custom activity subclasses. Event/log-name enums implement
  `From<YourEnum> for String`; strings remain accepted for custom values.
- Query scopes cover subject, causer, event and log names. Other predicates, such
  as JSON property filters, can be applied to retrieved activities in Rust. Log
  names are ORed; other filters are ANDed. Pagination runs in SQL in ID order.
- The provider selects authentication guards and resolves integer or string IDs
  through registered models. Without the provider, construct explicit references
  or install a custom resolver. `default_causer(None)` clears an override; only
  `caused_by_anonymous` forces anonymity. Use separate scopes for concurrent work.

## Model keys

For UUIDs or other string IDs, use a string-key table and implement `Model::key`
and `Model::set_key` instead of the integer ID methods. Return `Key::String` from
`key` and assign the string received by `set_key` to your ID field. Create that
table with `Database::create_keyed_table(table, true)`. Assign a UUID before saving
or override `generate_key` to generate one. The same API accepts ULIDs and other
string identifiers.

## Buffering and delivery

Requests and jobs must run inside `Application::scope`. Commands already do so.
Scope termination flushes on success, returned errors and unwinding panics before
resetting services. There is no Octane dependency; long-running workers use these
same per-request scopes.

A failed flush rolls back the batch and keeps pending activities for retry. Failed
termination retains scoped services too. Repair the connection or schema and
retry termination before starting another request. Reentrant flushing and flushing
inside an active transaction return errors. Each buffer has one destination; do
not change its table or flush it into a different database during a scope.

Hooks run once at logging time, before commit or buffer flush. Their output is
captured in deferred snapshots. Placeholders resolve before hooks run, so a hook's
new properties do not change the description retroactively. Unknown paths and null
placeholder values remain unchanged.

Configured audit connections wait for the subject's outer transaction commit.
Rolled-back savepoints discard their callbacks and descendants. For a custom sink,
use `log_after_commit` or `LoggedModels::with_activity_sink` with `save_prepared`.
After-commit callback errors propagate after the subject commits and stop later
callbacks. Writes to separate databases cannot be atomic.

Termination is not crash recovery. Process aborts or machine failure can lose
in-memory logs. Rust destructors cannot report failed I/O, so no process-exit flush
is attempted. Use a transactional outbox when delivery must survive process failure.
Neither implementation supplies an exactly-once protocol. Generic synchronous
model listeners are not after-commit jobs; their side effects aren't transactional.
After a rollback, reload models instead of retaining rolled-back IDs or values.

## Deliberate safety differences

These preserve intended logging functionality rather than reproducing coercions
or ambiguous failure behavior:

- Invalid configuration, IDs, enum values, dates and casts return typed errors.
  Null and false are distinct dirty values; integer and text polymorphic keys do
  not silently alias. SQL identifiers are restricted and values are bound.
- `Activity::extra` cannot overwrite reserved activity columns. Custom fields
  cannot replace the subject, causer or timestamps through a flattened map.
- Cleanup requires positive days and `--force` in production. Invalid/unknown
  arguments fail rather than broadening a destructive operation.
- Flushes are transactional and retryable. An error or unwinding panic restores
  the pending batch; reentrant flushing and flushing in an active transaction are
  rejected. Failed termination keeps the scope instead of silently losing logs.
- Description callback serialization fails explicitly instead of discarding
  behavior. No shell evaluation, executable-code deserialization or path-based
  code loading is used. The package does not need a filesystem or shell API.

The SQLite development dependency uses rusqlite 0.41.1 with bundled
libsqlite3-sys 0.39.1 to address RUSTSEC-2026-0459.

## Existing tables and database adapters

The activity table uses v5 column names, nullable JSON collections and UTC SQL
timestamps. The Rust API accepts signed Unix seconds. Back up existing tables and
review custom columns, timezones and morph names before importing data. Do not run
the create-table migration over an existing table. Describe its schema to the
database adapter and verify representative rows first.

The SQLite adapter preserves integer and text keys without coercion. Other SQL
dialects need their own adapter and migration review. MySQL maintenance statements
in the cleaning guide apply only to MySQL, not to the bundled SQLite adapter.

The library imports only the framework contracts; SQLite is a development dependency.
A replacement runtime must implement these contracts and pass the same suite.
Integration with any other runtime, its concurrency model and its database dialects
must be tested separately.

## Required framework contracts

The model integration uses these framework contracts:

- `Key`, keyed tables/CRUD and model key generation/state hooks for integer and
  string IDs, with null keys allowed only for unsaved references.
- `ModelRegistry`, shared morph metadata and typed observers, ordinary model
  lifecycle dispatch, raw/cast/accessor attributes, fillable/guarded metadata,
  relationships and soft-delete/restore operations.
- Scoped authentication with named guards, current users and model providers.
- Lifecycle termination hooks and `Application::scope`, including command scopes,
  error/panic paths and retained services when termination fails.
- Named `Connections` and `DatabaseFactory` for default/audit destinations.
- `transaction_level`, `after_commit`, nested savepoints and rollback-safe callback
  ownership. Generic synchronous observers are not themselves after-commit jobs.
- `insert_many`, a portable fallback and parameter-bounded SQLite bulk inserts.
- SQL `IN`/before predicates, filtered deletion, explicit indexes and dynamic
  migration names. `ColumnType::Key` preserves mixed polymorphic key types.

The framework guide documents these contracts. Rust examples in the package guides
compile and run as doctests.
