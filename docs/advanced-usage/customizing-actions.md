---
title: Customizing actions
weight: 7
---

The package uses action traits for its core operations. You can implement these to customize behavior.

## Available actions

### LogActivityAction

Called every time an activity is logged. Handles description placeholder replacement, transforming changes, and saving the activity to the database. The logger calls `before_activity_logged()` on the subject before saving.

### CleanActivityLogAction

Called by the `activitylog:clean` command. Handles deleting old activity records.

## Overriding an action

Create a struct that implements the original action trait and override the methods you want to customize:

```rust
use std::sync::mpsc::Sender;
use spatie_activitylog::{Activity, Database, Error, LogActivityAction, Result};

struct CustomLogActivityAction { queue: Sender<Activity> }

impl LogActivityAction for CustomLogActivityAction {
    fn save(&self, _database: &mut dyn Database, _table: &str, activity: &mut Activity) -> Result<()> {
        // Dispatch to a worker instead of saving synchronously.
        self.queue.send(activity.clone()).map_err(|error| Error::Backend(error.to_string()))
    }
}
```

Then register it on your logger:

```rust
use std::sync::Arc;
let mut logger = ActivityLog::default();
logger.log_action = Arc::new(CustomLogActivityAction { queue });
```

Set `logger.clean_action` to override cleanup. The example uses an in-process channel; use a durable queue for delivery across process restarts. Configure the logger in your service provider when using custom actions across requests.

## Manipulating changes

To modify the changes map before it's saved (e.g. removing sensitive fields), override `transform_changes()`:

```rust
use spatie_activitylog::{Activity, LogActivityAction, Result};

struct RedactPasswordAction;

impl LogActivityAction for RedactPasswordAction {
    fn transform_changes(&self, activity: &mut Activity) -> Result<()> {
        for key in ["attributes", "old"] {
            if let Some(values) = activity.attribute_changes.get_mut(key).and_then(|value| value.as_object_mut()) {
                values.remove("password");
            }
        }
        Ok(())
    }
}
```

## Overridable methods

### LogActivityAction

| Method | Description |
|--------|-------------|
| `resolve_description` | Resolves placeholders like `:subject.name` in the description |
| `transform_changes` | Modifies changes before saving; does nothing by default |
| `save` | Saves one activity and assigns its database ID |
| `save_many` | Saves a buffered batch in logging order |

Override both `save` and `save_many` when sending activities to a queue or another store.

### CleanActivityLogAction

| Method | Description |
|--------|-------------|
| `execute` | Deletes records before the cutoff, optionally limited to one log |
