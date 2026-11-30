---
title: Buffering activities
weight: 3
---

Immediate writes are the default and are recommended for automatic observers.
The real container has singleton and transient services, not the old runtime's scoped
bindings or termination callbacks. The provider rejects globally enabled buffering rather
than accepting activities into a transient buffer that nobody can flush.

For manual high-volume logging, construct an explicitly owned `ActivityLog` with
`Config { buffer: BufferConfig { enabled: true }, ..Config::default() }` and keep it for
the request or job. Clones share its buffer. Call `logger.flush().await?` before dropping it,
including when the request or job returns an error. The package does not flush from `Drop`.

Activities enter the buffer through the native `db::after_commit`. Source rollback discards
them. Hooks run at logging time, once. `log().await` returns `None` until the activity is
persisted; query after flushing to retrieve its ID.

A flush writes pending records in one native database transaction, in logging order.
A failed flush rolls back the batch and keeps pending entries for retry. A second successful
flush returns zero. Concurrent flush calls are serialized. Records with custom columns can
be mixed with records that omit them.

A flush requested inside a source transaction is deferred until commit and returns zero
immediately. Rollback cancels that flush request without removing existing pending records.
Keep destination configuration unchanged for the lifetime of a buffer.

The buffer is in memory, not a durable queue. Process failure can lose entries. Cancellation
at the moment a flush commits can leave an uncertain result; inspect the database before
retrying. No exactly-once guarantee is made. Use an application outbox when that matters.
