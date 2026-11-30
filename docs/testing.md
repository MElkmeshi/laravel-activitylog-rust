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
event dispatcher, container or worker implementations. The queue test selects the database
driver explicitly, checks that dispatch left a pending job and an unchanged model, then
runs the native worker and checks the changed model, audit record and empty queue.

CI runs stable checks on Linux, macOS and Windows, plus a Rust 1.99 MSRV job and an audit
job on Linux. Run the MSRV checks locally with `cargo +1.99.0 test --locked --all-targets`
and `cargo +1.99.0 test --locked --doc` after installing that toolchain.

This repository is private and the crate has `publish = false`. No publishing or release
step is configured. Do not publish these guides on a public documentation site.
