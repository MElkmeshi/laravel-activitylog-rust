---
title: Using multiple logs
weight: 5
---

## The default log

Without specifying a log name, the activities will be logged on the default log.

```rust
logger.activity(&mut database).log("hi")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
let last_activity = activities.last().unwrap();

assert_eq!(last_activity.log_name.as_deref(), Some("default"));
```

You can specify the name of the default log in the `default_log_name` key of the config file.

## Specifying a log

You can specify the log on which an activity must be logged by passing the log name to `in_log()`:

```rust
logger.activity(&mut database).in_log("other-log").log("hi")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
assert_eq!(activities.last().unwrap().log_name.as_deref(), Some("other-log"));
```

## Specifying a log for each model

By default, `ActivityModel` uses `default_log_name` from the config file to write the logs. To customize the log's name for each model, call the `use_log_name()` method when configuring the `LogOptions`.

```rust
use spatie_activitylog::{ActivityModel, LogOptions};
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().use_log_name("custom_log_name_for_this_model")
    }
}
```

## Using a backed enum as log name

Everywhere a log name is accepted, you can also pass an enum that implements `From<LogName> for String`. Its string value is what gets stored in the `log_name` column.

```rust
enum LogName { Orders, Auth }

impl From<LogName> for String {
    fn from(log: LogName) -> Self {
        match log {
            LogName::Orders => "orders".into(),
            LogName::Auth => "auth".into(),
        }
    }
}

logger.activity(&mut database).in_log(LogName::Orders).log("hi")?;

let activities = logger.query(&database, &ActivityQuery::default())?;
assert_eq!(activities.last().unwrap().log_name.as_deref(), Some("orders"));
```

This also works in `use_log`, `in_log` and `LogOptions::use_log_name`:

```rust
impl ActivityModel for NewsItem {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults().use_log_name(LogName::Orders)
    }
}
```

Because `log_name` is a string column, it's always read back as a string. If you want it converted into an enum, implement `TryFrom<&str>` for your enum:

```rust
enum LogName { Orders, Auth }

impl TryFrom<&str> for LogName {
    type Error = Error;
    fn try_from(value: &str) -> Result<Self> {
        match value {
            "orders" => Ok(Self::Orders),
            "auth" => Ok(Self::Auth),
            _ => Err(Error::Invalid(format!("unknown log name: {value}"))),
        }
    }
}
let log_name = activity.log_name.as_deref().map(LogName::try_from).transpose()?;
```

## Retrieving activity

There's also an `in_log` scope you can use:

```rust
let activities = logger.query(&database, &ActivityQuery::default().in_log(["other-log"]))?;
let both_logs = logger.query(&database,
    &ActivityQuery::default().in_log(["default", "other-log"]))?;
let orders = logger.query(&database, &ActivityQuery::default().in_log([LogName::Orders]))?;
let orders_and_auth = logger.query(&database,
    &ActivityQuery::default().in_log([LogName::Orders, LogName::Auth]))?;
```
