---
title: Introduction
weight: 1
---

Record application activity and native model changes in `activity_log`. Manual logging
uses an async fluent builder; automatic observers listen to real create/update/delete
events and store selected old and new values.

Start with [installation](installation-and-setup.md),
[logging activity](basic-usage/logging-activity.md) or
[logging model events](advanced-usage/logging-model-events.md).
Read [upgrading](upgrading.md) when updating the dependency or provider registration.

Install the package from Git; it is not published to crates.io.
