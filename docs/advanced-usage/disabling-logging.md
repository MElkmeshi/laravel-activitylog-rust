---
title: Disabling logging
weight: 6
---

`logger.disable_logging()` suppresses manual logging on that logger and its clones.
Call `enable_logging()` to re-enable it. `Config.enabled = false` disables fresh provider
loggers too. These switches do not remove previously buffered activities.

For one model, override `ActivityModel::activity_logging_enabled`. Native
`laravel::model::without_events(future).await` suppresses all model events for an operation,
including this package's observers and any other framework listeners. Bulk query writes
emit no model events. Separately resolved loggers do not share mutable switches.

Use `without_logging(future).await` to disable only activity logging across manual calls
and automatic observers for that future. Other native model listeners still run. Nested
scopes restore their enclosing setting, including after errors, panics or cancellation.
An already disabled logger stays disabled. The scope does not cross spawned-task or queue
boundaries; apply it inside the task or job when needed.
