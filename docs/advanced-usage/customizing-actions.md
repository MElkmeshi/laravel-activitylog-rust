---
title: Customizing persistence
weight: 7
---

Stand-in `LogActivityAction` and `CleanActivityLogAction` traits are removed. Activities
are stored with the native query builder, and `Activity` is a native ORM model.
Configure `Config.table_name` or `database_connection` for a different SQL destination.
Create its schema with an application migration.

Use [hooks](before-logging-hook.md) to enrich or redact an `ActivityDraft`. Add custom
columns using the native schema builder and fill them through `draft.extra`. For a durable
external sink, use an application outbox and native queue job rather than an in-memory
channel presented as durable logging. Cross-database writes are not atomic.
