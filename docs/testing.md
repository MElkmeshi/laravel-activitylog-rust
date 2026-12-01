---
title: Testing
weight: 99
---

Run `./scripts/check` from the package directory. It runs formatting, strict Clippy,
integration tests, executable Rust documentation, strict rustdoc, local link validation
and `cargo audit --deny warnings`. Install `cargo-audit` with
`cargo install cargo-audit --locked` first. Auditing requires RustSec database access.

Integration tests boot real applications with temporary SQLite files, run the actual
migrator and verify saved activities through the native ORM. There are no fake database,
event dispatcher, container or worker implementations. New application tests use
`#[laravel::test]` and native `event::fake` with selected event types. Each application
uses a fresh database and runs the native `migrate` command. The framework's
`refresh_database` currently panics when serializing Windows SQLite paths through SQLx;
using the migrator keeps the same test coverage on every operating system.
The queue test selects the database driver explicitly, checks that dispatch left a
pending job and an unchanged model, then
runs the native worker and checks the changed model, audit record and empty queue.

The custom activity model test covers a named database connection, tenant column, native
model events, buffering, typed queries and cleanup. Scoped-actor tests cover nested anonymous
overrides, errors, concurrent futures, lazy resolution, and independent model listeners.

CI runs stable checks on Linux, macOS and Windows, plus a Rust 1.99 MSRV job and an audit
job on Linux. Run the MSRV checks locally with `cargo +1.99.0 test --locked --all-targets`
and `cargo +1.99.0 test --locked --doc` after installing that toolchain.

Version 0.1.0 is published on crates.io. Run `cargo package --locked` to verify a local archive without publishing it.
Git authentication through `SPATIE_GITHUB_TOKEN` is optional for public dependencies.
