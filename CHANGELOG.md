# Changelog

## Unreleased

- Replace the bundled stand-in with published `laravel-rust = 0.1.0` crates.
- Use native ORM models, migrations, lifecycle events, transactions and console commands.
- Make logging, queries, cleanup and buffering asynchronous.
- Test real SQLite persistence, savepoints, failed-flush retry and a database queue worker.
- Require Rust 1.99; remove fake-only auth, soft-delete, cast, scoped-container and action APIs.
- Document explicit causers, owned buffers, unsupported features and breaking changes.
