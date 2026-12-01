---
title: Log options
weight: 2
---

Start with `LogOptions::defaults()`. No attributes are logged by default; event records
still include subject, description, event and timestamps.

- `log_only(["title", "text"])` selects database columns.
- `log_all()` selects every database column. This includes Serde-hidden fields, so prefer
  explicit safe columns for models with credentials or personal data.
- `log_except(["password"])` and `Config.default_except_attributes` remove selected columns.
- `log_only_dirty()` removes unchanged selected values on updates.
- `dont_log_empty_changes()` suppresses an activity when no selected value changed.
- `dont_log_if_attributes_changed_only(["updated_at"])` suppresses updates whose only raw
  changes are listed. Ignoring a column's output alone does not suppress an event.
- `use_log_name("content")` selects a log for this model.
- `set_description_for_event(callback)` replaces the event description. An empty result
  suppresses the activity.
- `use_attribute_raw_values(["title"])` selects raw instead of formatted snapshot values.

JSON subkeys use arrow paths, such as `meta->preferences->theme`. Unselected subkeys
are omitted. Related/accessor values explicitly supplied in a snapshot use dot paths,
such as `author.name`. Missing selected values are JSON null.

Select safe columns explicitly. The default snapshot reads native database values;
override both snapshot methods when you need custom current and previous representations.

```rust
use serde_json::json;
use spatie_activitylog::{LogOptions, ModelRef, ModelSnapshot};

let old = ModelSnapshot {
    reference: ModelRef::new("article", 7),
    attributes: json!({"title": "Draft", "secret": "private"}).as_object().unwrap().clone(),
    raw_attributes: Default::default(),
};
let new = ModelSnapshot {
    attributes: json!({"title": "Published", "secret": "private"}).as_object().unwrap().clone(),
    ..old.clone()
};
let changes = LogOptions::defaults()
    .log_only(["title"])
    .log_only_dirty()
    .changes("updated", &new, Some(&old), &[]);

assert_eq!(changes["old"], json!({"title": "Draft"}));
assert_eq!(changes["attributes"], json!({"title": "Published"}));
```

Callback-free options can be serialized with Serde. Serializing a description callback
returns an error; recreate executable callbacks in the model implementation instead.
