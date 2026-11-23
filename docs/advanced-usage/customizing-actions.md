---
title: Customizing actions
weight: 7
---

The package uses actions for its core operations. Implement their traits to customize behavior.

## Available actions

### LogActivityAction

Called every time an activity is logged. Handles description placeholders, transforming changes and saving the activity. The logger calls the subject's `before_activity_logged` hook before saving.

### CleanActivityLogAction

Called by the `activitylog:clean` command. Handles deleting old activity records.

## Overriding an action

Implement the action trait and override the methods you want to customize:

```rust
use std::sync::Arc;
use spatie_activitylog::{Activity, ActivityLog, LogActivityAction, Result};

struct CustomLogActivityAction;

impl LogActivityAction for CustomLogActivityAction {
    fn transform_changes(&self, activity: &mut Activity) -> Result<()> {
        activity.properties.insert("source".into(), "backoffice".into());
        Ok(())
    }
}

let mut logger = ActivityLog::default();
logger.log_action = Arc::new(CustomLogActivityAction);
```

Set `logger.clean_action` to override cleanup. Configure the resolved logger in your service provider when using custom actions across requests.

## Manipulating changes

To modify the changes before they're saved, override `transform_changes`. For example, remove sensitive fields:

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
# let mut activity = Activity::new(None, 0);
# activity.attribute_changes = serde_json::json!({"attributes": {"password": "secret", "name": "Freek"}, "old": {"password": "old"}}).as_object().unwrap().clone();
# RedactPasswordAction.transform_changes(&mut activity).unwrap();
# assert_eq!(activity.attribute_changes["attributes"], serde_json::json!({"name": "Freek"}));
# assert_eq!(activity.attribute_changes["old"], serde_json::json!({}));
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
