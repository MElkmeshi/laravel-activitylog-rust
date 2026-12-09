# Changelog

## 0.2.5 - 2026-12-09

- Support Laravel Rust 0.3 and require its unified database API.
- Require Package Tools 0.1.8 for Laravel Rust 0.3 migrations and update yanked lockfile dependencies.
- Thanks to Mohamed Elkmeshi (@MElkmeshi) for the Laravel Rust 0.3 support.

## 0.2.4 - 2026-12-07

- Require serde_json 1.0.157 or later to address RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

## 0.2.3

- Register bundled migrations on Laravel Rust 0.1 and 0.2 through Package Tools 0.1.6. Laravel 0.1.0 remains supported.
- Test the newest published Laravel release in CI alongside the oldest supported version.

## 0.2.2

- Add `.without_migrations()` to the default and custom-model providers through Package Tools 0.1.5 without changing public configuration structs. Auto-registration remains enabled by default.
- Keep logging and cleanup commands when applications own an existing table. Opting out skips all bundled migrations, including future additions; applications must supply missing schema.
- Thanks to MElkmeshi for reporting the collision and contributing the existing-table regression scenario in #13.

## 0.2.1 - 2026-12-03

- Read integer `subject_id` and `causer_id` columns, as created by the PHP package's `nullableMorphs`, through the new `ModelKey` type. Text keys keep working.
- Store empty `properties` and `attribute_changes` as `[]`, matching PHP's `json_encode` of an empty collection.
- Decode the full unsigned integer key range on MySQL and document typed bindings for integer-keyed PostgreSQL tables.
- Allow pre-1.0 Laravel Rust and package-tools releases, with tests for the lowest supported and latest versions.

## 0.1.1

- Stop enabling SQLite for consuming applications. Select a database driver on the application's Laravel dependency when upgrading from 0.1.0, despite the patch version.
- Rebuild bundled migrations when files in `database/migrations` change, including additions and renames.
- Check driver-neutral, PostgreSQL-only and MySQL-only consumers in CI. Keep transactional observers and custom activity models unchanged.
- Link Cargo documentation to the guides on spatie.be.

## 0.2.0

Published before the patch-only release policy. Contains the same feature-isolation and
migration-rebuild changes now available on the 0.1.1 line. The existing release remains published.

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
