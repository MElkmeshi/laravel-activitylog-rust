---
title: Installation and setup
weight: 4
---

Install this package from its Git repository. It has `publish = false` and is not on crates.io.

Use Rust 1.99 or newer. Depend on `laravel-rust = "=0.1.0"` with the `database-sqlite`
feature and this package through Git or a local path. The framework crate's Rust import is `laravel`.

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
The provider uses `spatie-laravel-package-tools`, pinned to its reviewed Git revision.
CI uses `SPATIE_GITHUB_TOKEN` for Git authentication when set. Public dependencies do not require it.

`ACTIVITYLOG_ENABLED` defaults to true. `ACTIVITYLOG_BUFFER_ENABLED` defaults to false.
Invalid environment values fail native environment validation. Global buffering is rejected
at boot because transient observers cannot own a shared flush lifecycle. Use an explicit
buffer for manual logging. Application `with_config` sections override environment defaults.

Configure the framework's `DB_CONNECTION=sqlite` and `DATABASE_URL`. Run the application's
`migrate` command. The provider adds the package's native migration to the normal migrator,
which records it in `migrations`. Alternatively, add `spatie_activitylog::migrations()`
to your own migration set. Do not register it twice.

`Activity` is a native ORM model over the default `activity_log` table. Properties and
changes are JSON; timestamps use `laravel::time::Timestamp`. Polymorphic IDs are text,
including integer IDs, UUIDs, ULIDs and string IDs such as `007`.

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
