use crate::{Attributes, Result};
use laravel::{db, model::model, time::Timestamp};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fmt, ops::Deref};

/// A polymorphic identity derived from a real framework model's metadata and key.
/// Keys are stored as text so integer, UUID, ULID and string models can share a log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelRef {
    /// Model morph name.
    pub kind: String,
    /// Primary key encoded as text.
    pub id: String,
}

impl ModelRef {
    /// Construct an identity without loading a model.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "accept both borrowed string keys and small integer keys without requiring an extra reference"
    )]
    pub fn new(kind: impl Into<String>, id: impl ToString) -> Self {
        Self {
            kind: kind.into(),
            id: id.to_string(),
        }
    }

    /// Read the morph name and primary key from a native model.
    pub fn of<M: crate::Model>(model: &M) -> Self {
        Self::new(M::META.morph, M::META.key.get(model))
    }
}

/// A stored morph key, read from a text column or from an integer column such as the one
/// PHP's `nullableMorphs` creates. Integer keys are read as their decimal text.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ModelKey(String);

impl ModelKey {
    /// Return the key as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Deref for ModelKey {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for ModelKey {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ModelKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for ModelKey {
    fn from(key: String) -> Self {
        Self(key)
    }
}

impl From<ModelKey> for String {
    fn from(key: ModelKey) -> Self {
        key.0
    }
}

impl PartialEq<str> for ModelKey {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for ModelKey {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl From<ModelKey> for db::Value<'_> {
    fn from(key: ModelKey) -> Self {
        key.0.into()
    }
}

impl<'a> From<&'a ModelKey> for db::Value<'a> {
    fn from(key: &'a ModelKey) -> Self {
        key.0.as_str().into()
    }
}

impl db::Nullable for ModelKey {
    fn null() -> db::Value<'static> {
        String::null()
    }
}

impl db::Decode for ModelKey {
    fn decode(row: &db::AnyRow, index: usize) -> laravel::Result<Self> {
        String::decode(row, index).map(Self).or_else(|text_error| {
            i64::decode(row, index)
                .map(|key| Self(key.to_string()))
                .or_else(|_| u64::decode(row, index).map(|key| Self(key.to_string())))
                .map_err(|_| text_error)
        })
    }
}

/// A persisted activity. This is a native ORM model, not a persistence adapter.
#[model(table = "activity_log")]
pub struct Activity {
    /// Auto-incrementing activity key.
    pub id: i64,
    /// Named log, if selected.
    pub log_name: Option<String>,
    /// Description after placeholder substitution and hooks.
    pub description: String,
    /// Subject morph name.
    pub subject_type: Option<String>,
    /// Subject primary key, from a text or integer column.
    pub subject_id: Option<ModelKey>,
    /// Actor morph name.
    pub causer_type: Option<String>,
    /// Actor primary key, from a text or integer column.
    pub causer_id: Option<ModelKey>,
    /// Model event or application-defined event name.
    pub event: Option<String>,
    /// Selected new attributes and old values for model events; `[]` when empty, as PHP stores it.
    pub attribute_changes: Value,
    /// Application-supplied JSON properties; `[]` when empty, as PHP stores it.
    pub properties: Value,
    /// Activity creation time.
    pub created_at: Timestamp,
    /// Activity update time.
    pub updated_at: Timestamp,
}

impl Activity {
    /// Return the subject identity when both its type and key are present.
    pub fn subject(&self) -> Option<ModelRef> {
        Some(ModelRef::new(
            self.subject_type.as_ref()?,
            self.subject_id.as_ref()?,
        ))
    }

    /// Return the actor identity when both its type and key are present.
    pub fn causer(&self) -> Option<ModelRef> {
        Some(ModelRef::new(
            self.causer_type.as_ref()?,
            self.causer_id.as_ref()?,
        ))
    }

    /// Read a property by exact key or a dotted object/array path.
    pub fn get_property(&self, path: &str) -> Option<&Value> {
        get_path(self.properties.as_object()?, path)
    }
}

/// Mutable data passed through hooks before an activity is inserted.
#[derive(Debug, Clone)]
pub struct ActivityDraft {
    /// Named log, if selected.
    pub log_name: Option<String>,
    /// Description to persist.
    pub description: String,
    /// Model the activity concerns.
    pub subject: Option<ModelRef>,
    /// Actor responsible for the activity, if known.
    pub causer: Option<ModelRef>,
    /// Model event or application-defined event name.
    pub event: Option<String>,
    /// Selected new attributes and old values.
    pub attribute_changes: Attributes,
    /// Application-supplied JSON properties.
    pub properties: Attributes,
    /// Activity creation time.
    pub created_at: Timestamp,
    /// Activity update time.
    pub updated_at: Timestamp,
    /// Columns added by application migrations. Read them using the query builder or your own model.
    pub extra: Attributes,
}

impl ActivityDraft {
    pub(crate) fn values(&self) -> Result<db::Values> {
        let mut values = db::values! {
            log_name: self.log_name.clone(),
            description: self.description.clone(),
            subject_type: self.subject.as_ref().map(|r| r.kind.clone()),
            subject_id: self.subject.as_ref().map(|r| r.id.clone()),
            causer_type: self.causer.as_ref().map(|r| r.kind.clone()),
            causer_id: self.causer.as_ref().map(|r| r.id.clone()),
            event: self.event.clone(),
            attribute_changes: php_json(&self.attribute_changes),
            properties: php_json(&self.properties),
            created_at: self.created_at,
            updated_at: self.updated_at,
        };
        for (key, value) in &self.extra {
            if [
                "id",
                "log_name",
                "description",
                "subject",
                "causer",
                "subject_type",
                "subject_id",
                "causer_type",
                "causer_id",
                "event",
                "attribute_changes",
                "properties",
                "created_at",
                "updated_at",
            ]
            .contains(&key.as_str())
            {
                return Err(crate::Error::ReservedColumn(key.clone()));
            }
            let value: db::Value<'static> = match value {
                Value::Null => None::<String>.into(),
                Value::String(value) => value.clone().into(),
                Value::Bool(value) => (*value).into(),
                Value::Number(value) if value.is_i64() => value.as_i64().into(),
                Value::Number(value) if value.is_u64() => value.as_u64().into(),
                Value::Number(value) => value.as_f64().into(),
                value => db::Value::json(value),
            };
            values = values.set(key.clone(), value);
        }
        Ok(values)
    }
}

/// PHP's `json_encode` writes an empty collection as a list.
fn php_json(attributes: &Attributes) -> Value {
    if attributes.is_empty() {
        Value::Array(Vec::new())
    } else {
        Value::Object(attributes.clone())
    }
}

pub(crate) fn get_path<'a>(attributes: &'a Attributes, path: &str) -> Option<&'a Value> {
    if let Some(value) = attributes.get(path) {
        return Some(value);
    }
    let mut segments = path.split('.');
    let mut value = attributes.get(segments.next()?)?;
    for segment in segments {
        value = match value {
            Value::Array(values) => values.get(segment.parse::<usize>().ok()?)?,
            _ => value.get(segment)?,
        };
    }
    Some(value)
}

/// Package migrations, registered automatically by the service provider.
pub fn migrations() -> db::Migrations {
    spatie_package_tools::migrations!("database/migrations")
}

/// Filters apply in SQL, ordered by ascending activity ID.
#[derive(Debug, Default, Clone)]
#[must_use]
pub struct ActivityQuery {
    logs: Option<Vec<String>>,
    subject: Option<ModelRef>,
    causer: Option<ModelRef>,
    event: Option<String>,
    limit: Option<u64>,
    offset: u64,
}

impl ActivityQuery {
    /// Select named logs. An empty list matches no activities.
    pub fn in_log(mut self, logs: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.logs = Some(logs.into_iter().map(Into::into).collect());
        self
    }
    /// Select a subject by morph name and primary key.
    pub fn for_subject(mut self, subject: ModelRef) -> Self {
        self.subject = Some(subject);
        self
    }
    /// Select activities concerning a native model.
    pub fn for_model<M: crate::Model>(self, subject: &M) -> Self {
        self.for_subject(ModelRef::of(subject))
    }
    /// Select an actor by morph name and primary key.
    pub fn caused_by(mut self, causer: ModelRef) -> Self {
        self.causer = Some(causer);
        self
    }
    /// Select activities attributed to a native model.
    pub fn caused_by_model<M: crate::Model>(self, causer: &M) -> Self {
        self.caused_by(ModelRef::of(causer))
    }
    /// Select an exact event name.
    pub fn for_event(mut self, event: impl Into<String>) -> Self {
        self.event = Some(event.into());
        self
    }
    /// Return at most this many activities.
    pub fn limit(mut self, limit: u64) -> Self {
        self.limit = Some(limit);
        self
    }
    /// Skip this many activities in ascending ID order.
    pub fn offset(mut self, offset: u64) -> Self {
        self.offset = offset;
        self
    }

    pub(crate) async fn get<M: crate::Model>(&self, mut query: db::Builder) -> Result<Vec<M>> {
        if let Some(logs) = &self.logs {
            query = query.filter(db::col("log_name").is_in(logs.clone()));
        }
        for (name, reference) in [("subject", &self.subject), ("causer", &self.causer)] {
            if let Some(reference) = reference {
                query = query
                    .filter(db::col(format!("{name}_type")).eq(reference.kind.clone()))
                    .filter(db::col(format!("{name}_id")).eq(reference.id.clone()));
            }
        }
        if let Some(event) = &self.event {
            query = query.filter(db::col("event").eq(event.clone()));
        }
        if let Some(limit) = self.limit {
            query = query.limit(limit);
        }
        Ok(query
            .select(
                M::META
                    .columns
                    .iter()
                    .map(|column| column.name)
                    .collect::<Vec<_>>(),
            )
            .order_by("id")
            .offset(self.offset)
            .get::<M>()
            .await?)
    }
}
