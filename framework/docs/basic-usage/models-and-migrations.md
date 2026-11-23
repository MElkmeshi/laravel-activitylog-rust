---
title: Models and migrations
weight: 3
---

`Database` is the persistence seam. `SqliteDatabase::memory` uses real SQLite in memory; `open` persists to a local file. Tables have an implicit auto-incrementing integer `id`, typed nullable/non-nullable columns, and optional composite unique constraints. Migrations have names and forward-only `up` methods. Each migration and its journal entry commit together; an error rolls both back. Reapplying a journaled name skips it. Do not change a migration after applying it; checksums and schema-drift detection are not implemented.

```rust
use serde::{Serialize, Deserialize};
use spatie_laravel_contracts::{Result, database::{Column, ColumnType, Database, Migration, Model, Models, Table}};
use spatie_laravel_standin::{adapters::LocalEvents, database::SqliteDatabase};

struct CreateNotes;
impl Migration for CreateNotes {
    fn name(&self) -> &'static str { "001_create_notes" }
    fn up(&self, database: &mut dyn Database) -> Result<()> {
        database.create_table(&Table {
            name: "notes".into(),
            columns: vec![Column { name: "title".into(), kind: ColumnType::Text, nullable: false }],
            unique: vec![],
        })
    }
}
#[derive(Serialize, Deserialize)]
struct Note { id: Option<i64>, title: String }
impl Model for Note {
    const TABLE: &'static str = "notes";
    fn id(&self) -> Option<i64> { self.id }
    fn set_id(&mut self, id: i64) { self.id = Some(id); }
}
let mut database = SqliteDatabase::memory()?;
database.migrate(&[&CreateNotes])?;
let events = LocalEvents::default();
let mut notes = Models::<Note>::new(&mut database, &events);
let mut note = Note { id: None, title: "First note".into() };
notes.save(&mut note)?;
assert_eq!(notes.find(note.id.unwrap())?.unwrap().title, "First note");
# Ok::<(), spatie_laravel_contracts::Error>(())
```

`Models` serializes an object and manages its key. Integer models implement `id`/`set_id`; text, UUID and ULID models implement `key`/`set_key` and use `create_keyed_table(table, true)`. Supply keys in advance or implement `generate_key`. `exists` distinguishes loaded state from preallocated keys. Null keys are valid only for unsaved references, not persisted rows. `save` inserts new models or updates existing ones; `find`, `query`, and `delete` are explicit. Queries combine equality, per-column `any_of` and `before` predicates with AND, use ascending key order, and support a limit and offset. Nullable filters match SQL null. Values are bound parameters. Invalid identifiers, unknown columns, wrong types, missing required columns, and unique violations return errors.

`ModelRef { kind, id }` is a typed polymorphic reference with an integer, string or null `Key`. Register models by morph name in `runtime.models_mut()`. `ModelRegistry::resolve` loads attributes and applies the model's casts; it normally excludes soft-deleted records. `Relation::belongs_to` and `has_many` define related models and key columns. `ModelRegistry::related` resolves requested dotted paths, including nested relations, rather than loading a cyclic graph eagerly. Relationship names accept snake_case or camelCase. Use another table and a composite unique constraint for a pivot. Automatic joins and referential checks on polymorphic references are not implemented.

`Model::casts` supplies `AttributeCast` definitions for booleans, numbers, strings, JSON, formatted dates, backed enums and custom fallible conversions. Date inputs are Unix seconds or RFC3339 strings; formats use Jiff's strftime syntax. Invalid inputs return errors. `raw_attributes` retains persistence values and `attributes` returns cast/accessor values. Override `attributes` for accessors, `fillable`/`guarded` for selection metadata, and `hydrate` for custom deserialization. Timestamp assignment and general global scopes remain application responsibilities.

Use `Application::models::<M>(database)` or `Models::for_runtime` for automatic typed observers registered through `ModelRegistry::observe`. These receive created, updated, retrieved, deleted, restored and custom events, with the prior model for updates. `soft_delete` and `restore` update the model's configured `soft_delete_column`. Raw `Database` writes do not dispatch model events. `Models::new` remains available with a standalone `Events` implementation and no runtime registry.

The standalone `Events` path dispatches `model.<table>.created`, `.updated`, or `.deleted` with the serialized model. Both event paths notify synchronously, not through an outbox. A listener error occurs **after the write**; without an explicit transaction the write remains. Within a transaction, database changes roll back on an error, but listener side effects do not. Do not treat these events as after-commit events or use them for production audit guarantees. Transaction closures must not retain model ids from rolled-back inserts. Nested transactions use savepoints. Use `Database::after_commit` explicitly when a callback must wait for the outer commit; rollback discards callbacks registered in that savepoint or its descendants. Callbacks are fallible but cannot undo a completed commit.
