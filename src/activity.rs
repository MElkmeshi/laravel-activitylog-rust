use crate::{Attributes, Result};
use laravel::{db, model::model, time::Timestamp};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A polymorphic identity derived from a real framework model's metadata and key.
/// Keys are stored as text so integer, UUID, ULID and string models can share a log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelRef {
    pub kind: String,
    pub id: String,
}

impl ModelRef {
    pub fn new(kind: impl Into<String>, id: impl ToString) -> Self {
        Self {
            kind: kind.into(),
            id: id.to_string(),
        }
    }

    pub fn of<M: crate::Model>(model: &M) -> Self {
        Self::new(M::META.morph, M::META.key.get(model))
    }
}

/// A persisted activity. This is a native ORM model, not a persistence adapter.
#[model(table = "activity_log")]
pub struct Activity {
    pub id: i64,
    pub log_name: Option<String>,
    pub description: String,
    pub subject_type: Option<String>,
    pub subject_id: Option<String>,
    pub causer_type: Option<String>,
    pub causer_id: Option<String>,
    pub event: Option<String>,
    pub attribute_changes: Value,
    pub properties: Value,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Activity {
    pub fn subject(&self) -> Option<ModelRef> {
        Some(ModelRef::new(
            self.subject_type.as_ref()?,
            self.subject_id.as_ref()?,
        ))
    }

    pub fn causer(&self) -> Option<ModelRef> {
        Some(ModelRef::new(
            self.causer_type.as_ref()?,
            self.causer_id.as_ref()?,
        ))
    }

    pub fn get_property(&self, path: &str) -> Option<&Value> {
        get_path(self.properties.as_object()?, path)
    }
}

/// Mutable data passed through hooks before an activity is inserted.
#[derive(Debug, Clone)]
pub struct ActivityDraft {
    pub log_name: Option<String>,
    pub description: String,
    pub subject: Option<ModelRef>,
    pub causer: Option<ModelRef>,
    pub event: Option<String>,
    pub attribute_changes: Attributes,
    pub properties: Attributes,
    pub created_at: Timestamp,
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
            attribute_changes: Value::Object(self.attribute_changes.clone()),
            properties: Value::Object(self.properties.clone()),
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
                return Err(crate::Error::Invalid(format!(
                    "custom column conflicts with activity field: {key}"
                )));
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
    db::migrations!("database/migrations")
}

/// Filters apply in SQL, ordered by ascending activity ID.
#[derive(Debug, Default, Clone)]
pub struct ActivityQuery {
    pub logs: Option<Vec<String>>,
    pub subject: Option<ModelRef>,
    pub causer: Option<ModelRef>,
    pub event: Option<String>,
    pub limit: Option<u64>,
    pub offset: u64,
}

impl ActivityQuery {
    pub fn in_log(mut self, logs: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.logs = Some(logs.into_iter().map(Into::into).collect());
        self
    }
    pub fn for_subject(mut self, subject: ModelRef) -> Self {
        self.subject = Some(subject);
        self
    }
    pub fn for_model<M: crate::Model>(self, subject: &M) -> Self {
        self.for_subject(ModelRef::of(subject))
    }
    pub fn caused_by(mut self, causer: ModelRef) -> Self {
        self.causer = Some(causer);
        self
    }
    pub fn caused_by_model<M: crate::Model>(self, causer: &M) -> Self {
        self.caused_by(ModelRef::of(causer))
    }
    pub fn for_event(mut self, event: impl Into<String>) -> Self {
        self.event = Some(event.into());
        self
    }
    pub fn limit(mut self, limit: u64) -> Self {
        self.limit = Some(limit);
        self
    }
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
