use crate::{ActivityDraft, Attributes, Model, ModelRef, Result, activity::get_path};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeSet, sync::Arc};

type EventDescription = Arc<dyn Fn(&str) -> String + Send + Sync>;

/// Select columns and control how model events become activities.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LogOptions {
    pub log_name: Option<String>,
    pub log_empty_changes: bool,
    pub log_only_dirty: bool,
    pub log_attributes: Vec<String>,
    pub log_except_attributes: Vec<String>,
    pub dont_log_if_attributes_changed_only: Vec<String>,
    pub attribute_raw_values: Vec<String>,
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

impl LogOptions {
    pub fn defaults() -> Self {
        Self::default()
    }
    pub fn log_all(self) -> Self {
        self.log_only(["*"])
    }
    pub fn log_only_dirty(mut self) -> Self {
        self.log_only_dirty = true;
        self
    }
    pub fn dont_log_empty_changes(mut self) -> Self {
        self.log_empty_changes = false;
        self
    }
    pub fn log_empty_changes(mut self) -> Self {
        self.log_empty_changes = true;
        self
    }
    pub fn use_log_name(mut self, name: impl Into<String>) -> Self {
        self.log_name = Some(name.into());
        self
    }
    pub fn log_only(mut self, names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.log_attributes = names.into_iter().map(Into::into).collect();
        self
    }
    pub fn log_except(mut self, names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.log_except_attributes = names.into_iter().map(Into::into).collect();
        self
    }
    pub fn dont_log_if_attributes_changed_only(
        mut self,
        names: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.dont_log_if_attributes_changed_only = names.into_iter().map(Into::into).collect();
        self
    }
    pub fn use_attribute_raw_values(
        mut self,
        names: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.attribute_raw_values = names.into_iter().map(Into::into).collect();
        self
    }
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

/// Explicit snapshots allow applications to supply redacted, related or formatted values.
#[derive(Debug, Clone)]
pub struct ModelSnapshot {
    pub reference: ModelRef,
    pub attributes: Attributes,
    pub raw_attributes: Attributes,
}

/// Opt a native framework model into activity logging.
pub trait ActivityModel: Model {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
    }
    fn events_to_be_recorded(&self) -> Vec<String> {
        ["created", "updated", "deleted"].map(str::to_owned).into()
    }
    fn activity_logging_enabled(&self) -> bool {
        true
    }

    /// Uses database column names, including fields hidden by Serde. Select safe columns explicitly.
    /// Override this method for related/accessor data; there is no runtime model registry.
    fn activity_snapshot(&self) -> Result<ModelSnapshot> {
        let mut attributes = Attributes::new();
        // The native query value's JSON encoding preserves dates, JSON, UUIDs and typed NULLs.
        for field in Self::META.columns {
            let value = column_json((field.value)(self))?;
            attributes.insert(field.name.into(), value);
        }
        Ok(ModelSnapshot {
            reference: ModelRef::of(self),
            raw_attributes: attributes.clone(),
            attributes,
        })
    }

    /// Override alongside custom snapshots when old formatted values differ from stored columns.
    fn activity_old_snapshot(
        &self,
        changes: &laravel::model::Changes<Self>,
    ) -> Result<ModelSnapshot> {
        let mut old = self.activity_snapshot()?;
        for change in changes {
            let value = column_json(change.old.clone())?;
            old.attributes.insert(change.column.into(), value.clone());
            old.raw_attributes.insert(change.column.into(), value);
        }
        Ok(old)
    }

    fn before_activity_logged(&self, _activity: &mut ActivityDraft, _event: &str) -> Result<()> {
        Ok(())
    }
}

fn column_json(value: laravel::db::Value<'_>) -> Result<Value> {
    use laravel::db::Value as V;
    Ok(match value {
        V::Boolean(v) => json!(v),
        V::SmallInteger(v) => json!(v),
        V::Integer(v) => json!(v),
        V::BigInteger(v) => json!(v),
        V::UnsignedInteger(v) => json!(v),
        V::Real(v) => json!(v),
        V::Double(v) => json!(v),
        V::Text(v) => json!(v),
        V::Binary(v) => json!(v),
        V::Date(v) => json!(v),
        V::Time(v) => json!(v),
        V::DateTime(v) => json!(v),
        V::Timestamp(v) => json!(v),
        V::Uuid(v) => json!(v),
        V::Ulid(v) => json!(v),
        V::Decimal(v) => v
            .map(|v| Value::String(v.to_string()))
            .unwrap_or(Value::Null),
        V::Json(Some(v)) => serde_json::to_value(v)?,
        V::Json(None) => Value::Null,
        V::Vector(v) => json!(v),
        _ => {
            return Err(crate::Error::Invalid(
                "unsupported model column value; override activity_snapshot".into(),
            ));
        }
    })
}
