# Changelog

## Unreleased

- Accept closures directly in `before_logging`; keep callback storage internal.
- Make logger configuration read-only and query filters accessible through fluent methods.
- Replace string validation errors with typed variants; see the upgrading guide.
- Separate log-option selection from model snapshots and avoid cloning serialized models.
- Require public API documentation and `Debug`, with additional Clippy ownership and docs checks.
- Execute guide examples for model events, buffering, cleanup, hooks and selected changes.
- Replace the bundled stand-in with published `laravel-rust = 0.1.0` crates.
- Use native ORM models, migrations, lifecycle events, transactions and console commands.
- Make logging, queries, cleanup and buffering asynchronous.
- Test real SQLite persistence, savepoints, failed-flush retry and a database queue worker.
- Require Rust 1.99; remove fake-only auth, soft-delete, cast, scoped-container and action APIs.
- Document explicit causers, owned buffers, unsupported features and breaking changes.
