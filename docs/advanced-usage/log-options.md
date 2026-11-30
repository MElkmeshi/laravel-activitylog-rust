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

The native framework uses typed columns and compile-time fill structures, not runtime
fillable/guarded arrays. There are no `log_fillable` or `log_unguarded` shims. Select the
columns explicitly. The default snapshot reads native database values; override both
snapshot methods when you need custom current and previous representations.

Callback-free options can be serialized with Serde. Serializing a description callback
returns an error; recreate executable callbacks in the model implementation instead.
