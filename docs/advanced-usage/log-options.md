---
title: Log Options
weight: 10
---

Customization of how your models will be logged is controlled by implementing `get_activitylog_options()`. This method is optional. If not implemented, the package uses sensible defaults (logs events but no attribute changes).

The most basic example of an Activity logged model is:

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

To customize what gets logged, override `get_activitylog_options()`:

```rust
use spatie_activitylog::{ActivityModel, LogOptions};

impl ActivityModel for YourModel {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
            .log_fillable()
            .log_only_dirty()
    }
}
```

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
let options = LogOptions::defaults();
```

### logAll

Log all attributes on the model. Equivalent to `log_only(["*"])`.

```rust
let options = LogOptions::defaults().log_all();
```

### logUnguarded

Log changes to all attributes that are not listed in `Model::guarded`.

```rust
let options = LogOptions::defaults().log_unguarded();
```

This can be combined with `log_fillable` or `log_only`. The final set of logged attributes is the union of all sources.

### logFillable

Log changes to all attributes listed in `Model::fillable`.

```rust
let options = LogOptions::defaults().log_fillable();
```

This can be combined with `log_unguarded` or `log_only`. The final set of logged attributes is the union of all sources.

### dontLogFillable

Stop logging fillable attributes of the model.

```rust
let options = LogOptions::defaults().dont_log_fillable();
```

### logOnlyDirty

Log changes that have actually changed after the update.

```rust
let options = LogOptions::defaults().log_only_dirty();
```

### logOnly

Only log changes to these specific attributes.

```rust
let options = LogOptions::defaults().log_only(["name", "text"]);
```

### logExcept

Convenient method for excluding specific attributes from logging. These are merged with `Config::default_except_attributes`.

```rust
let options = LogOptions::defaults().log_except(["password"]);
```

### dontLogIfAttributesChangedOnly

Don't trigger an activity if only these attributes changed.

```rust
let options = LogOptions::defaults().dont_log_if_attributes_changed_only(["updated_at"]);
```

### dontLogEmptyChanges

Don't store empty logs. Empty logs can occur when you're tracking specific attributes but none of them actually changed.

```rust
let options = LogOptions::defaults().dont_log_empty_changes();
```

### logEmptyChanges

Allow storing empty logs.

```rust
let options = LogOptions::defaults().log_empty_changes();
```

### useLogName

Customize the log name.

```rust
let options = LogOptions::defaults().use_log_name("system");
```

### useAttributeRawValues

Skip accessors and casts for these attributes when logged.

```rust
let options = LogOptions::defaults().use_attribute_raw_values(["name"]);
```

### setDescriptionForEvent

Customize the log description using a callback.

```rust
let options = LogOptions::defaults()
    .set_description_for_event(|event| format!("This model has been {event}"));
```
