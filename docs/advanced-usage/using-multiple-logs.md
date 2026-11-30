---
title: Using multiple logs
weight: 5
---

`Config.default_log_name` defaults to `Some("default")`. Override it on a pending activity
with `.in_log("security")`, or use `.use_log(None)` for an unnamed log. Set
`LogOptions::use_log_name("content")` for a model's automatic events.

Query one or several names with `ActivityQuery::default().in_log(["security", "content"])`.
Names are ORed, while subject, causer and event filters are ANDed. An empty list matches
nothing. Query ordering and pagination run in SQL. Custom log-name enums can implement
`From<YourEnum> for String`; stored and retrieved names are strings.
