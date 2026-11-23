---
title: Disabling logging
weight: 6
---

You can disable all logging globally for the current request by calling

```rust
use spatie_activitylog::ActivityLog;
logger.disable_logging();
```

If you want to enable logging again, call `logger.enable_logging()`.

## Without logging

If you want to run a block of code without any logging, you can use the `without_logging()` method.

```rust
logger.without_logging(|| {
    // ...
});
```

Everything that would produce an activitylog (model events, explicit calls) won't save an activity. The previous state is restored afterwards, including when the block returns an error or unwinds.

To disable logging for a specific model instance instead of globally, see the [per-model disabling](logging-model-events.md#disabling-logging-on-demand) section.
