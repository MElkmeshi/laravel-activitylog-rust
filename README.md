# Record application activities and model changes

Private, unpublished package. Do not publish this crate or these integration notes.

`spatie-activitylog` stores activities in SQLite through `laravel-rust = 0.1.0`.
It uses the framework's native models, migrations, database transactions, event dispatcher
and console commands. There is no bundled framework or database adapter.

## Installation

Requires Rust 1.99 or newer and a C compiler for SQLite. Add these dependencies:

```toml
[dependencies]
laravel = { package = "laravel-rust", version = "=0.1.0", default-features = false, features = ["database-sqlite"] }
spatie-activitylog = { path = "../laravel-activitylog-rust" }
```

Register `ActivitylogServiceProvider` in `Application::configure().with_providers(...)`.
Run your application's `migrate` command to create `activity_log`.

## Usage

This complete example boots a real application, runs the package migration, writes an
activity and reads it through the native ORM. Ordinary application code only needs the
logging and query calls inside the scope.

```rust
use laravel::{Application, testing::MakesConsoleRequests};
use spatie_activitylog::{Activity, ActivityLog, ActivitylogServiceProvider};

# #[tokio::main]
# async fn main() -> laravel::Result<()> {
let directory = tempfile::tempdir()?;
let app = Application::configure()
    .for_testing(directory.path())
    .with_env("DB_CONNECTION", "sqlite")
    .with_env("DATABASE_URL", "sqlite::memory:")
    .with_providers(|providers| { providers.add(ActivitylogServiceProvider); })
    .create();

app.command("migrate --force --no-interaction").await.assert_successful();
app.scope(async || -> laravel::Result<()> {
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
    Ok(())
}).await?;
# Ok(())
# }
```

Implement `ActivityModel` for a native `#[model]` and register
`ActivitylogServiceProvider::observe::<YourModel>(events)` in `with_events` to log
ordinary creates, updates and deletes. Select safe columns using `LogOptions::log_only`.

## Guides

- [Installation and transactions](docs/installation-and-setup.md)
- [Logging activity](docs/basic-usage/logging-activity.md)
- [Logging model events](docs/advanced-usage/logging-model-events.md)
- [Log options](docs/advanced-usage/log-options.md)
- [Buffering](docs/advanced-usage/buffering.md)
- [Cleanup](docs/basic-usage/cleaning-up-the-log.md)
- [Upgrading and integration limits](docs/upgrading.md)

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
