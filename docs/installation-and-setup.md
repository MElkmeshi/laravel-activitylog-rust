---
title: Installation and setup
weight: 4
---

Install version 0.2.5 from crates.io:

```toml
[dependencies]
spatie-laravel-activitylog = "0.2.5"
laravel = { package = "laravel-rust", version = ">=0.3.0, <1.0", default-features = false, features = ["database-sqlite"] }
```

Use Rust 1.99 or newer. The package enables Laravel's backend-neutral `database` feature,
not a database driver. Select `database-sqlite`, `database-mysql` or `database-postgres`
on the application's Laravel dependency. When upgrading from 0.1.0 to 0.1.1, explicitly enable the
driver your application uses. SQLite is enabled only for this package's own tests.
This patch release changes default features; review your driver selection before updating.
The framework crate's Rust import is `laravel`.

Register the provider at application boot:

```rust
use laravel::Application;
use spatie_activitylog::{service_provider, Config};

let app = Application::configure()
    .replace_env(laravel::config::Env::default())
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| {
        config.set(Config {
            default_log_name: Some("application".into()),
            ..Config::default()
        });
    })
    .create();
assert_eq!(app.config().section::<Config>().clean_after_days, 365);
```

The Cargo package is `spatie-laravel-activitylog`; Rust imports remain `spatie_activitylog`.
The provider uses `spatie-laravel-package-tools` 0.1.8 or newer from crates.io to register migrations on Laravel Rust 0.3. Version 0.2.5 requires Laravel Rust 0.3 because the framework replaced its database transaction types.
CI uses `SPATIE_GITHUB_TOKEN` for Git authentication when set. Public dependencies do not require it.

`ACTIVITYLOG_ENABLED` defaults to true. `ACTIVITYLOG_BUFFER_ENABLED` defaults to false.
Invalid environment values fail native environment validation. Global buffering is rejected
at boot because transient observers cannot own a shared flush lifecycle. Use an explicit
buffer for manual logging. Application `with_config` sections override environment defaults.

Configure the framework's `DB_CONNECTION=sqlite` and `DATABASE_URL`. Run the application's
`migrate` command. The provider adds the package's native migration to the normal migrator,
which records it in `migrations`. Alternatively, add `spatie_activitylog::migrations()`
to your own migration set. Do not register it twice.

### Using an existing table

When the application owns the schema, register `service_provider().without_migrations()`.
For a custom model, use `service_provider_with_model::<Audit>().without_migrations()`.
This keeps the logger and cleanup command but skips all bundled migrations, including
future additions. Auto-registration remains enabled without this call.

Unlike PHP's published migrations, Rust migrations are embedded in the crate. The application
must supply any missing tables and columns and check that its schema is compatible.
Opting out does not validate or upgrade an existing PHP database.

The package's `build.rs` watches `database/migrations`, so adding or renaming a bundled
migration triggers recompilation. Application-owned migration directories need their
own Cargo directory watch, as described in Laravel's package development guide.

`Activity` is a native ORM model over the default `activity_log` table. Properties and
changes are JSON; timestamps use `laravel::time::Timestamp`. Polymorphic IDs are text,
including integer IDs, UUIDs, ULIDs and string IDs such as `007`.

Existing tables created by the PHP package can also have integer morph columns.
`Activity` reads these keys as decimal text through `ModelKey`. Writes and
`ActivityQuery` filters still bind keys as text. SQLite and MySQL convert those bindings
for integer columns, but PostgreSQL requires typed bindings. Use text morph columns or
application-owned typed queries and writes for integer-keyed PostgreSQL tables.
Keep the existing table and migration history; do not run the bundled create-table
migration over it. Empty properties and changes are written as `[]`.

The provider registers a transient logger. A fresh resolution starts with fresh state,
so a previous request's causer or disabled flag cannot leak. Keep and clone one logger
within a request when you need shared overrides. To include automatic observers, use
`with_causer(actor, future)` or `without_logging(future)`. See [buffering](advanced-usage/buffering.md).

## A different table or connection

Set `Config.table_name` and `Config.database_connection` to select a table and an existing
framework connection name. Create that schema with an application migration on the target
database. The bundled migration always creates `activity_log` on the connection being migrated.
The package query and cleanup methods use the configured destination; `Activity::query()`
uses its model's default table and connection. Use the former for custom destinations.

<a id="database-transactions"></a>

## Database transactions

Use `laravel::db::transaction`. Immediate activity writes on the default connection join
the transaction and its savepoints. A rollback removes both the model change and its log.
Observers run through the native dispatcher's `listen_at_dispatch`, inside the transaction.

Named audit destinations wait for the source transaction's outer commit using
`db::after_commit`. Rollbacks discard them. Different databases are not atomic: if an audit
insert fails after commit, the model remains committed and the framework reports an
after-commit error. Use an application outbox if you require crash-safe cross-database delivery.
