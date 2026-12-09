---
title: Upgrading
weight: 7
---

## From 0.2.4 to 0.2.5

Upgrade Laravel Rust to 0.3 or newer. Laravel Rust replaced `AnyTransaction`, `AnyConnection` and `AnyRow` with concrete database types; Activitylog's migrations and row decoding now use that API. Existing activity data needs no migration. Applications staying on Laravel Rust 0.1 or 0.2 must use Activitylog 0.2.4 or earlier.

## From 0.2.0 to 0.2.1

`Activity::subject_id` and `Activity::causer_id` are now `Option<ModelKey>` instead of
`Option<String>`, so rows written by the PHP package, whose `nullableMorphs` key columns are
integers, can be read. `ModelKey` dereferences to `str`, so `as_deref()` keeps working; call
`String::from(key)` where an owned string is needed. Empty `properties` and
`attribute_changes` are now stored as `[]`, as PHP stores them, instead of `{}`.

This patch release includes a public field type change. See
[installation and setup](installation-and-setup.md) for the limitations of integer-keyed
PostgreSQL tables. No migration is needed for the package's existing text-keyed schema.

## From 0.1.0 to 0.1.1

Select `database-sqlite`, `database-mysql` or `database-postgres` on your application's
Laravel dependency. This patch release no longer enables SQLite transitively.
Transactional observers, authentication and custom activity models are unchanged.

Version 0.2.0 contains the same fixes as 0.1.1. The current release line is 0.2;
update to `spatie-laravel-activitylog = "0.2.1"` for later fixes. No data migration is
required between 0.1.1 and 0.2.0.

## From an earlier checkout

- Register hooks with `logger.before_logging(|draft| { ...; Ok(()) })` instead of
  wrapping callbacks in `Arc`. The `BeforeLogging` type is now internal.
- Read logger settings with `logger.config()`. Configure a logger at construction;
  destination and buffering settings can no longer change while it holds pending records.
- Build queries through `ActivityQuery::default()` and its fluent methods instead of
  setting query fields directly.
- Match validation failures using `Error::InvalidRetention`, `RetentionOutOfRange`,
  `ReservedColumn(name)`, `InvalidModelAttributes`, `UnsupportedColumnValue` or
  `BufferedObservers` instead of inspecting `Error::Invalid` strings. Application hooks
  can convert their errors through `laravel::Error` into `Error::Framework`.
- Change the Cargo dependency to `spatie-laravel-activitylog` and update its Git revision.
  Rust imports remain `spatie_activitylog`. Regenerate your lockfile.
- Register `service_provider()` instead of the former provider unit type. Model observers
  are now registered through `observe::<Model>(events)` in `with_events`.
- To select an application activity model, use `service_provider_with_model::<Audit>()`,
  resolve `ModelActivityLog<Audit>`, and register `observe_with_model::<Subject, Audit>`.
  See [custom activity models](advanced-usage/customizing-actions.md).
- The Rust command type is now `CleanActivityLog<Audit>` (the standard `Activity` model
  is the default type). The provider registers it automatically. Custom models can
  override `ActivityRecord::clean_activities` for retention rules.
- Defaults read `ACTIVITYLOG_ENABLED` and `ACTIVITYLOG_BUFFER_ENABLED`. Application typed
  config runs afterward. Keep automatic buffering disabled; explicit buffers require `flush`.
- Default actors now resolve when `log` executes or before `tap`. Explicit builder actors
  and changes made in `tap` remain authoritative. Use `with_causer` for actor overrides
  spanning automatic model events, and `without_logging` to suppress those events' logs.
- CI uses `SPATIE_GITHUB_TOKEN` only when set; public Git dependencies work without it.
  The current crate line is 0.2 on crates.io.

Back up existing tables before importing data. Do not run the create-table migration over
an existing table; register `service_provider().without_migrations()` instead. This skips
all bundled migrations, including future additions. Custom schemas and model destinations
remain application-owned, including any missing tables or columns.
