---
title: Upgrading
weight: 7
---

## From 0.1.0 to 0.1.1

Select `database-sqlite`, `database-mysql` or `database-postgres` on your application's
Laravel dependency. This patch release no longer enables SQLite transitively.
Transactional observers, authentication and custom activity models are unchanged.

Version 0.2.0 was published before the patch-only policy and contains the same fixes.
Applications staying on the 0.1 line should select `spatie-laravel-activitylog = "0.1.1"`.
No data migration is required between these releases.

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
  The current crate line is 0.1.1 on crates.io.

Back up existing tables before importing data. Do not run the create-table migration over
an existing table. Custom schemas and model destinations remain application-owned.
