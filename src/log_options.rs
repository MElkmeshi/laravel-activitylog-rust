use crate::{Attributes, ModelSnapshot, activity::get_path};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeSet, sync::Arc};

type EventDescription = Arc<dyn Fn(&str) -> String + Send + Sync>;

/// Select columns and control how model events become activities.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
#[must_use]
pub struct LogOptions {
    /// Override the logger's default log name for this model.
    pub log_name: Option<String>,
    /// Keep events with no selected changes; enabled by default.
    pub log_empty_changes: bool,
    /// Omit unchanged selected values on updates.
    pub log_only_dirty: bool,
    /// Selected column names, paths or `*` for all columns.
    pub log_attributes: Vec<String>,
    /// Columns excluded from selected values.
    pub log_except_attributes: Vec<String>,
    /// Suppress updates when only these raw columns changed.
    pub dont_log_if_attributes_changed_only: Vec<String>,
    /// Selected columns read from raw rather than formatted snapshots.
    pub attribute_raw_values: Vec<String>,
    /// Optional event description callback. Callbacks cannot be serialized.
    #[serde(serialize_with = "serialize_description", skip_deserializing)]
    pub description_for_event: Option<EventDescription>,
}

fn serialize_description<S: serde::Serializer>(
    description: &Option<EventDescription>,
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    if description.is_some() {
        return Err(serde::ser::Error::custom(
            "description callbacks cannot be serialized; configure them in the model implementation",
        ));
    }
    serializer.serialize_none()
}

impl Default for LogOptions {
    fn default() -> Self {
        Self {
            log_name: None,
            log_empty_changes: true,
            log_only_dirty: false,
            log_attributes: Vec::new(),
            log_except_attributes: Vec::new(),
            dont_log_if_attributes_changed_only: Vec::new(),
            attribute_raw_values: Vec::new(),
            description_for_event: None,
        }
    }
}

impl std::fmt::Debug for LogOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LogOptions")
            .field("log_name", &self.log_name)
            .field("log_empty_changes", &self.log_empty_changes)
            .field("log_only_dirty", &self.log_only_dirty)
            .field("log_attributes", &self.log_attributes)
            .field("log_except_attributes", &self.log_except_attributes)
            .field(
                "dont_log_if_attributes_changed_only",
                &self.dont_log_if_attributes_changed_only,
            )
            .field("attribute_raw_values", &self.attribute_raw_values)
            .field(
                "description_for_event",
                &self.description_for_event.as_ref().map(|_| "<callback>"),
            )
            .finish()
    }
}

impl LogOptions {
    /// Start with no selected attributes and empty event logging enabled.
    pub fn defaults() -> Self {
        Self::default()
    }
    /// Select every snapshot column, including Serde-hidden values.
    pub fn log_all(self) -> Self {
        self.log_only(["*"])
    }
    /// Omit unchanged selected values on updates.
    pub fn log_only_dirty(mut self) -> Self {
        self.log_only_dirty = true;
        self
    }
    /// Suppress events whose selected changes are empty.
    pub fn dont_log_empty_changes(mut self) -> Self {
        self.log_empty_changes = false;
        self
    }
    /// Keep events even when selected changes are empty.
    pub fn log_empty_changes(mut self) -> Self {
        self.log_empty_changes = true;
        self
    }
    /// Override the logger's default log name.
    pub fn use_log_name(mut self, name: impl Into<String>) -> Self {
        self.log_name = Some(name.into());
        self
    }
    /// Replace the selected columns or paths. Use `*` to include all columns.
    pub fn log_only(mut self, names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.log_attributes = names.into_iter().map(Into::into).collect();
        self
    }
    /// Replace the excluded columns.
    pub fn log_except(mut self, names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.log_except_attributes = names.into_iter().map(Into::into).collect();
        self
    }
    /// Suppress updates when only the supplied raw columns changed.
    pub fn dont_log_if_attributes_changed_only(
        mut self,
        names: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.dont_log_if_attributes_changed_only = names.into_iter().map(Into::into).collect();
        self
    }
    /// Read these selected values from the raw snapshot.
    pub fn use_attribute_raw_values(
        mut self,
        names: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.attribute_raw_values = names.into_iter().map(Into::into).collect();
        self
    }
    /// Compute descriptions from event names. An empty description suppresses the event.
    pub fn set_description_for_event(
        mut self,
        callback: impl Fn(&str) -> String + Send + Sync + 'static,
    ) -> Self {
        self.description_for_event = Some(Arc::new(callback));
        self
    }

    fn names(&self, snapshot: &ModelSnapshot, except: &[String]) -> BTreeSet<String> {
        let mut names = BTreeSet::new();
        for name in &self.log_attributes {
            if name == "*" {
                names.extend(snapshot.attributes.keys().cloned());
            } else {
                names.insert(name.clone());
            }
        }
        names.retain(|name| !self.log_except_attributes.contains(name) && !except.contains(name));
        names
    }

    fn extract(&self, snapshot: &ModelSnapshot, names: &BTreeSet<String>) -> Attributes {
        let mut result = Attributes::new();
        for name in names {
            let attributes = if self.attribute_raw_values.contains(name) {
                &snapshot.raw_attributes
            } else {
                &snapshot.attributes
            };
            if name.contains("->") {
                let path = name.replace("->", ".");
                set_path(
                    &mut result,
                    &path,
                    get_path(attributes, &path).cloned().unwrap_or(Value::Null),
                );
            } else {
                result.insert(
                    name.clone(),
                    get_path(attributes, name).cloned().unwrap_or(Value::Null),
                );
            }
        }
        result
    }

    /// Select event attributes, applying exclusions and dirty-value filtering.
    /// Deleted events contain `old`; created events contain `attributes`; updates contain both.
    pub fn changes(
        &self,
        event: &str,
        new: &ModelSnapshot,
        old: Option<&ModelSnapshot>,
        except: &[String],
    ) -> Attributes {
        let names = self.names(new, except);
        if names.is_empty() {
            return Attributes::new();
        }
        let mut attributes = self.extract(new, &names);
        if event == "deleted" {
            return Attributes::from_iter([("old".into(), Value::Object(attributes))]);
        }
        let mut changes = Attributes::new();
        if event == "updated" {
            let mut previous = old.map(|old| self.extract(old, &names)).unwrap_or_else(|| {
                attributes
                    .keys()
                    .map(|key| (key.clone(), Value::Null))
                    .collect()
            });
            if self.log_only_dirty {
                attributes.retain(|key, value| previous.get(key) != Some(value));
                previous.retain(|key, _| attributes.contains_key(key));
            }
            changes.insert("old".into(), Value::Object(previous));
        }
        changes.insert("attributes".into(), Value::Object(attributes));
        changes
    }
}

fn set_path(attributes: &mut Attributes, path: &str, value: Value) {
    if let Some((key, rest)) = path.split_once('.') {
        let nested = attributes.entry(key).or_insert_with(|| json!({}));
        if !nested.is_object() {
            *nested = json!({});
        }
        if let Some(nested) = nested.as_object_mut() {
            set_path(nested, rest, value);
        }
    } else {
        attributes.insert(path.into(), value);
    }
}
