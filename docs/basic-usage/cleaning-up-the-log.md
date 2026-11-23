---
title: Cleaning up the log
weight: 2
---

After using the package for a while, you might have recorded a lot of activity. This package provides an `activitylog:clean` command to clean the log.

Running this command will result in the deletion of all recorded activity that is older than the number of days specified in the `clean_after_days` key of the config file.

```rust
let output = app.run("activitylog:clean", &[])?;
```

You can use your application's scheduler to run the clean up command now and then. Pass `--force` for unattended runs in production. This is to prevent accidental data loss.

## Define the log to clean

If you want to clean just one log, you can define it as a command argument. It will filter the `log_name` attribute of the activity.

```rust
let output = app.run("activitylog:clean", &["my_log_channel".into()])?;
```

## Overwrite the days to keep per call

You can define the days to keep for each call as a command option. This will overwrite the config for this run.

```rust
let output = app.run("activitylog:clean", &["--days=7".into()])?;
```

## MySQL: rebuild index and reclaim space after clean

After cleaning, the database table might still use more space than expected. If your database adapter uses MySQL, you can run the following commands to reclaim space:

```sql
OPTIMIZE TABLE activity_log;
```

or

```sql
ANALYZE TABLE activity_log;
```

*These SQL operations will lock read/write access to the database. Only run them when the server is in maintenance mode.* They do not apply to SQLite.
