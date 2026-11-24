---
title: Buffering activities
weight: 8
---

By default, each activity is saved to the database immediately with its own `INSERT` query. If your application logs many activities during a single request (for example, when updating multiple models in a loop), this can result in a significant number of queries.

When buffering is enabled, activities are collected in memory during the request and inserted in bulk when the request scope ends.

## When to use buffering

You should only enable buffering if your application logs a high volume of activities per request. For most applications that log just a handful of activities per request, the default behavior is perfectly fine.

Buffering is most useful when:

- You update many models in a single request (e.g., batch operations)
- You have endpoints that trigger a large number of model events
- You want to reduce database load from activity logging

## Enabling the buffer

Set `activitylog.buffer.enabled` to `true` in your application config:

```rust
use spatie_laravel_contracts::Config as _;
use spatie_laravel_standin::JsonConfig;
let mut config = JsonConfig::default();
config.set("activitylog.buffer.enabled", serde_json::json!(true))?;
```

Boot with `ActivitylogServiceProvider`, bind your `DatabaseFactory` and run requests or jobs inside `Application::scope`, as shown in [installation and setup](../installation-and-setup.md). All existing logging code (both automatic model event logging and manual calls) will be buffered automatically.

## How it works

When buffering is enabled:

1. Activities are collected in an in-memory buffer instead of being saved immediately
2. At scope termination, buffered activities with the same attributes are inserted together, in logging order, within a transaction
3. For queue workers, the buffer is flushed after each job completes

The provider flushes on successful completion, returned errors and unwinding panics. When the subject is in a [database transaction](../installation-and-setup.md#database-transactions), its activities enter the buffer only after commit.

## Things to be aware of

### No ID until flush

Buffered activities will not have a database ID until the buffer is flushed. If you need the activity ID immediately after logging, do not enable buffering.

```rust
let activity = logger.activity(&mut database).log("some activity")?.unwrap();

// With buffering enabled, activity.id will be None here.
// The activity will be saved when the request scope ends.
```

Query saved activities to get their IDs. Hooks run once at logging time, and their output is captured in deferred snapshots. A failed flush rolls back the batch and retains pending activities for retry. Reentrant flushing and flushing inside an active transaction return errors. Keep one destination table and database per buffer within a scope.

### Works with long-running workers

The buffer is registered as a scoped binding, which means it is automatically reset between requests. Run each request in `Application::scope` so activities are flushed correctly.

### Works with queues

The buffer is automatically flushed after each queued job completes (or fails). Wrap each job in `Application::scope`. Activities logged within a job will be bulk inserted when that job finishes.

Failed termination retains scoped services. Repair the connection or schema and retry termination before starting another request. Termination is not crash recovery: process aborts and machine failure can lose in-memory logs. Use a transactional outbox when delivery must survive process failure. No process-exit flush or exactly-once delivery is promised.
