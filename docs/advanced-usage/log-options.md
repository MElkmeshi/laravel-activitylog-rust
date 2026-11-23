---
title: Log Options
weight: 10
---

Customization of how your models will be logged is controlled by implementing `get_activitylog_options`. This method is optional. If not implemented, the package logs events but no attribute changes.

The most basic example of an activity-logged model is:

```rust
use serde::{Deserialize, Serialize};
use spatie_activitylog::{ActivityModel, Model};

#[derive(Deserialize, Serialize)]
struct YourModel { id: Option<i64>, name: String }

impl Model for YourModel {
    const TABLE: &'static str = "your_models";
    fn id(&self) -> Option<i64> { self.id }
    fn set_id(&mut self, id: i64) { self.id = Some(id); }
}

impl ActivityModel for YourModel {}
```

To customize what gets logged, return `LogOptions::defaults().log_fillable().log_only_dirty()` from `get_activitylog_options`. Register the model as shown in [logging model events](logging-model-events.md).

The call to `LogOptions::defaults()` yields the following default options:

```rust
use spatie_activitylog::LogOptions;

let options = LogOptions::defaults();
assert_eq!(options.log_name, None);
assert!(options.log_empty_changes);
assert!(!options.log_fillable);
assert!(!options.log_only_dirty);
assert!(!options.log_unguarded);
assert!(options.log_attributes.is_empty());
assert!(options.log_except_attributes.is_empty());
assert!(options.dont_log_if_attributes_changed_only.is_empty());
assert!(options.attribute_raw_values.is_empty());
assert!(options.description_for_event.is_none());
```

## Options methods

### defaults

Start configuring a model with the default options.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults();
```

### logAll

Log all attributes on the model. Equivalent to `log_only(["*"])`.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_all();
```

### logUnguarded

Log changes to all attributes that are not listed in `Model::guarded`.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_unguarded();
```

This can be combined with `log_fillable` or `log_only`. The final set of logged attributes is the union of all sources.

### logFillable

Log changes to all attributes listed in `Model::fillable`.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_fillable();
```

This can be combined with `log_unguarded` or `log_only`. The final set of logged attributes is the union of all sources.

### dontLogFillable

Stop logging fillable attributes of the model.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_fillable().dont_log_fillable();
```

### logOnlyDirty

Only log attributes that have actually changed after the update.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_all().log_only_dirty();
```

### logOnly

Only log changes to these specific attributes.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_only(["name", "text"]);
```

### logExcept

Exclude specific attributes from being logged. These are merged with `Config::default_except_attributes`.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_all().log_except(["password"]);
```

### dontLogIfAttributesChangedOnly

Don't trigger an activity if only these attributes changed.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().dont_log_if_attributes_changed_only(["updated_at"]);
```

### dontLogEmptyChanges

Don't store empty logs. Empty logs can occur when you're tracking specific attributes but none of them actually changed.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_only(["name"]).log_only_dirty().dont_log_empty_changes();
```

### logEmptyChanges

Allow storing empty logs.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_empty_changes();
```

### useLogName

Customize the log name.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().use_log_name("system");
```

### useAttributeRawValues

Skip accessors and casts for these attributes when logged.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults().log_only(["name"]).use_attribute_raw_values(["name"]);
```

### setDescriptionForEvent

Customize the log description using a callback.

```rust
# use spatie_activitylog::LogOptions;
let options = LogOptions::defaults()
    .set_description_for_event(|event| format!("This model has been {event}"));
```
