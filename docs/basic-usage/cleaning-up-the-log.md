---
title: Cleaning up the log
weight: 2
---

The provider registers the native console command `activitylog:clean`.
Run it through your application binary, optionally with a log name and `--days=30`.
Without `--days`, it uses `Config.clean_after_days` (365 by default).

The command rejects zero, negative, nonnumeric and overflowing day counts. In production,
it refuses deletion unless `--force` is present. It prints the number of deleted records.

For code-driven cleanup, call `logger.clean(days, Some("security")).await?`, or pass
`None` for all logs. This direct API validates positive days but has no production prompt;
the caller authorizes deletion. Only records strictly older than now minus the specified
number of 24-hour days are deleted. An activity exactly at the cutoff survives.

Cleanup uses the configured table and connection. A null log name is included when
cleaning all logs, but is not selected by a named-log filter.

An application activity model can override `ActivityRecord::clean_activities` to apply
its own retention policy. The command and direct API both use that policy. See
[custom activity models](../advanced-usage/customizing-actions.md).
