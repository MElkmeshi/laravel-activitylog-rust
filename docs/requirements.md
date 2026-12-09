---
title: Requirements
weight: 3
---

Requires Rust 1.99 or newer, edition 2024, and `laravel-rust >=0.3.0, <1.0` with `database-sqlite`.
SQLite dependencies need a C compiler. Tests use the framework's real SQLite database,
migrator, ORM, dispatcher, container, console and database queue worker.
