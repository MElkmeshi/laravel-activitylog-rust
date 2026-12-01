# Record application activities and model changes

Install this package from Git. It is not published to crates.io.

`spatie-laravel-activitylog` stores activities in SQLite through `laravel-rust = 0.1.0`.
It uses the framework's native models, migrations, database transactions, event dispatcher
and console commands. There is no bundled framework or database adapter.

## Installation

Requires Rust 1.99 or newer and a C compiler for SQLite. Add these dependencies:

```toml
[dependencies]
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false, features = ["database-sqlite"] }
spatie-laravel-activitylog = { git = "https://github.com/spatie/laravel-activitylog-rust" }
```

Register `service_provider()` in `Application::configure().with_providers(...)`.
Run your application's `migrate` command to create `activity_log`.

## Usage

1. Register the provider and run migrations.
2. Create a logger for the request or job.
3. Chain properties and call `log().await?`.
4. Read activities with the native ORM or `ActivityQuery`.

This example writes an activity and reads its saved properties:

```rust
use spatie_activitylog::{Activity, ActivityLog};
# use laravel::{Application, testing::MakesConsoleRequests};

# #[tokio::main]
# async fn main() -> laravel::Result<()> {
# let directory = tempfile::tempdir()?;
# let app = Application::configure()
#     .for_testing(directory.path())
#     .with_env("DB_CONNECTION", "sqlite")
#     .with_env("DATABASE_URL", "sqlite::memory:")
#     .with_providers(|providers| { providers.add(spatie_activitylog::service_provider()); })
#     .create();
# app.command("migrate --force --no-interaction").await.assert_successful();
# app.scope(async || -> laravel::Result<()> {
let logger = ActivityLog::default();
let id = logger.activity()
    .in_log("security")
    .with_property("ip", "127.0.0.1")
    .log("Signed in")
    .await?
    .unwrap();

let activity = Activity::find_or_fail(id).await?;
assert_eq!(activity.description, "Signed in");
assert_eq!(activity.properties["ip"], "127.0.0.1");
# Ok(())
# }).await?;
# Ok(())
# }
```

Implement `ActivityModel` for a native `#[model]` and register
`observe::<YourModel>(events)` in `with_events` to log
ordinary creates, updates and deletes. Select safe columns using `LogOptions::log_only`.

- `with_causer(Some(ModelRef::of(&user)), future).await` attributes manual logs and
  automatic model events in that future to an actor.
- `without_logging(future).await` suppresses activity logging without disabling other
  model listeners. Both scopes restore the enclosing setting on errors or cancellation.
- `service_provider_with_model::<YourActivity>()` selects a native activity model that
  implements `ActivityRecord`. Use `ModelActivityLog<YourActivity>` and
  `observe_with_model::<YourModel, YourActivity>` with it.
- Typed config reads `ACTIVITYLOG_ENABLED` and `ACTIVITYLOG_BUFFER_ENABLED` through the
  framework environment. Application config overrides provider defaults.
- `logger.before_logging(|draft| { ...; Ok(()) })` adds an ordered callback shared by
  the logger's clones. Settings are immutable after construction and readable with `config()`.
- Errors distinguish invalid retention, reserved custom columns, invalid model attributes,
  unsupported column values, buffered observers, serialization and framework failures.

## Guides

- [Installation and transactions](docs/installation-and-setup.md)
- [Logging activity](docs/basic-usage/logging-activity.md)
- [Logging model events](docs/advanced-usage/logging-model-events.md)
- [Log options](docs/advanced-usage/log-options.md)
- [Buffering](docs/advanced-usage/buffering.md)
- [Custom activity models](docs/advanced-usage/customizing-actions.md)
- [Cleanup](docs/basic-usage/cleaning-up-the-log.md)
- [Upgrading](docs/upgrading.md)

## Testing

Run `./scripts/check` for formatting, strict Clippy, integration tests, executable
documentation, documentation links and dependency auditing. CI runs stable on Linux,
macOS and Windows, plus Rust 1.99 MSRV checks.

Tests boot real framework applications with temporary SQLite files and run `migrate`.
They exercise ORM lifecycle events, dirty values and JSON subkeys, integer/UUID/string
keys, transaction/savepoint rollback, explicit buffering and retry, SQL filtering,
custom columns, cleanup, and a real database queue job processed by `queue:work`.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/laravel-activitylog-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).
