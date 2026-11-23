---
title: Changelog
weight: 8
---

## Unreleased

Local contracts, a synchronous stand-in runtime, SQLite persistence, test adapters,
an example command runner and executable guides. No public release.

Activitylog integration adds integer/text keys, typed model observers, casts/raw
attributes, relationships, soft deletes, scoped auth, termination hooks, named
connections, nested transactions, after-commit callbacks, bulk inserts, indexes
and SQL filtering/deletion. The SQLite adapter keeps bundled SQLite and now uses
rusqlite 0.41.1 / libsqlite3-sys 0.39.1 for RUSTSEC-2026-0459.
