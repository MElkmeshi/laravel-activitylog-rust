use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use spatie_laravel_contracts::{
    Error, Result,
    database::{Attributes, Column, ColumnType, Database, Migration, ModelRef, Query, Table},
};

/// Timestamps are signed Unix seconds. JSON values use the model's serialized representation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Activity {
    pub id: Option<i64>,
    pub log_name: Option<String>,
    pub description: String,
    pub subject: Option<ModelRef>,
    pub causer: Option<ModelRef>,
    pub event: Option<String>,
    #[serde(default, deserialize_with = "nullable_attributes")]
    pub attribute_changes: Attributes,
    #[serde(default, deserialize_with = "nullable_attributes")]
    pub properties: Attributes,
    pub created_at: Option<i64>,
    pub updated_at: Option<i64>,
    #[serde(flatten)]
    pub extra: Attributes,
}

fn nullable_attributes<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Attributes, D::Error> {
    match Value::deserialize(deserializer)? {
        Value::Null => Ok(Attributes::new()),
        Value::Object(attributes) => Ok(attributes),
        Value::Array(values) => Ok(values
            .into_iter()
            .enumerate()
            .map(|(index, value)| (index.to_string(), value))
            .collect()),
        _ => Err(serde::de::Error::custom("expected a property collection")),
    }
}

impl Activity {
    pub fn new(log_name: Option<String>, timestamp: i64) -> Self {
        Self {
            id: None,
            log_name,
            description: String::new(),
            subject: None,
            causer: None,
            event: None,
            attribute_changes: Map::new(),
            properties: Map::new(),
            created_at: Some(timestamp),
            updated_at: Some(timestamp),
            extra: Map::new(),
        }
    }

    pub fn get_property(&self, path: &str) -> Option<&Value> {
        get_path(&self.properties, path)
    }

    pub fn changes(&self) -> &Attributes {
        &self.attribute_changes
    }

    pub(crate) fn attributes(&self) -> Result<Attributes> {
        for key in self.extra.keys() {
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
                return Err(Error::Invalid(format!(
                    "custom column conflicts with activity field: {key}"
                )));
            }
        }
        let Value::Object(mut attributes) = serde_json::to_value(self)? else {
            unreachable!()
        };
        attributes.remove("id");
        for (name, reference) in [("subject", &self.subject), ("causer", &self.causer)] {
            attributes.remove(name);
            attributes.insert(
                format!("{name}_type"),
                reference
                    .as_ref()
                    .map(|reference| Value::String(reference.kind.clone()))
                    .unwrap_or(Value::Null),
            );
            attributes.insert(
                format!("{name}_id"),
                reference
                    .as_ref()
                    .map(|reference| serde_json::to_value(&reference.id))
                    .transpose()?
                    .unwrap_or(Value::Null),
            );
        }
        for (name, time) in [
            ("created_at", self.created_at),
            ("updated_at", self.updated_at),
        ] {
            attributes.insert(
                name.into(),
                time.map(Self::timestamp)
                    .transpose()?
                    .unwrap_or(Value::Null),
            );
        }
        Ok(attributes)
    }

    pub(crate) fn timestamp(seconds: i64) -> Result<Value> {
        let date = jiff::Timestamp::from_second(seconds)
            .map_err(|error| Error::Invalid(error.to_string()))?;
        Ok(Value::String(
            jiff::fmt::strtime::format("%Y-%m-%d %H:%M:%S", date)
                .map_err(|error| Error::Invalid(error.to_string()))?,
        ))
    }

    fn from_attributes(mut row: Attributes) -> Result<Self> {
        for name in ["subject", "causer"] {
            let kind = row.remove(&format!("{name}_type")).unwrap_or(Value::Null);
            let id = row.remove(&format!("{name}_id")).unwrap_or(Value::Null);
            row.insert(
                name.into(),
                if kind.is_null() {
                    Value::Null
                } else {
                    serde_json::json!({"kind":kind,"id":id})
                },
            );
        }
        for name in ["created_at", "updated_at"] {
            if let Some(Value::String(date)) = row.get(name) {
                let date = jiff::civil::DateTime::strptime("%Y-%m-%d %H:%M:%S", date)
                    .and_then(|date| jiff::tz::Offset::UTC.to_timestamp(date))
                    .map_err(|error| Error::Invalid(error.to_string()))?;
                row.insert(name.into(), Value::from(date.as_second()));
            }
        }
        Ok(serde_json::from_value(Value::Object(row))?)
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

/// Use additional columns together with `Activity::extra` for custom activity records.
pub struct ActivityMigration {
    pub table: String,
    pub extra_columns: Vec<Column>,
}

impl Default for ActivityMigration {
    fn default() -> Self {
        Self {
            table: "activity_log".into(),
            extra_columns: Vec::new(),
        }
    }
}

impl Migration for ActivityMigration {
    fn name(&self) -> &str {
        &self.table
    }
    fn up(&self, database: &mut dyn Database) -> Result<()> {
        let mut columns: Vec<_> = [
            ("log_name", ColumnType::Text, true),
            ("description", ColumnType::Text, false),
            ("subject_type", ColumnType::Text, true),
            ("subject_id", ColumnType::Key, true),
            ("causer_type", ColumnType::Text, true),
            ("causer_id", ColumnType::Key, true),
            ("event", ColumnType::Text, true),
            ("attribute_changes", ColumnType::Json, true),
            ("properties", ColumnType::Json, true),
            ("created_at", ColumnType::Text, true),
            ("updated_at", ColumnType::Text, true),
        ]
        .into_iter()
        .map(|(name, kind, nullable)| Column {
            name: name.into(),
            kind,
            nullable,
        })
        .collect();
        columns.extend(self.extra_columns.clone());
        database.create_table(&Table {
            name: self.table.clone(),
            columns,
            unique: Vec::new(),
        })?;
        for columns in [
            &["log_name"][..],
            &["subject_type", "subject_id"],
            &["causer_type", "causer_id"],
            &["created_at"],
        ] {
            database.create_index(&self.table, columns)?;
        }
        Ok(())
    }
}

#[derive(Debug, Default, Clone)]
pub struct ActivityQuery {
    pub logs: Option<Vec<String>>,
    pub subject: Option<ModelRef>,
    pub causer: Option<ModelRef>,
    pub event: Option<String>,
    pub limit: Option<usize>,
    pub offset: usize,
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
    pub fn caused_by(mut self, causer: ModelRef) -> Self {
        self.causer = Some(causer);
        self
    }
    pub fn for_event(mut self, event: impl Into<String>) -> Self {
        self.event = Some(event.into());
        self
    }
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = offset;
        self
    }

    pub fn get(&self, database: &dyn Database, table: &str) -> Result<Vec<Activity>> {
        let mut equals = Attributes::new();
        if let Some(subject) = &self.subject {
            equals.insert("subject_type".into(), Value::String(subject.kind.clone()));
            equals.insert("subject_id".into(), serde_json::to_value(&subject.id)?);
        }
        if let Some(causer) = &self.causer {
            equals.insert("causer_type".into(), Value::String(causer.kind.clone()));
            equals.insert("causer_id".into(), serde_json::to_value(&causer.id)?);
        }
        if let Some(event) = &self.event {
            equals.insert("event".into(), Value::from(event.clone()));
        }
        let any_of = self
            .logs
            .as_ref()
            .map(|logs| {
                std::collections::BTreeMap::from_iter([(
                    "log_name".into(),
                    logs.iter().cloned().map(Value::String).collect(),
                )])
            })
            .unwrap_or_default();
        let rows = database.query(
            table,
            &Query {
                equals,
                any_of,
                limit: self
                    .limit
                    .map(u32::try_from)
                    .transpose()
                    .map_err(|_| Error::Invalid("query limit exceeds u32".into()))?,
                offset: self
                    .offset
                    .try_into()
                    .map_err(|_| Error::Invalid("query offset exceeds u32".into()))?,
                ..Query::default()
            },
        )?;
        rows.into_iter().map(Activity::from_attributes).collect()
    }
}

/// Resolve relationships in the application's model registry, including its soft-delete policy.
pub trait SubjectResolver {
    fn resolve(
        &self,
        reference: &ModelRef,
        include_soft_deleted: bool,
    ) -> Result<Option<Attributes>>;
}

impl Activity {
    pub fn subject(
        &self,
        resolver: &dyn SubjectResolver,
        include_soft_deleted: bool,
    ) -> Result<Option<Attributes>> {
        self.subject
            .as_ref()
            .map(|reference| resolver.resolve(reference, include_soft_deleted))
            .transpose()
            .map(Option::flatten)
    }
    pub fn causer(&self, resolver: &dyn SubjectResolver) -> Result<Option<Attributes>> {
        self.causer
            .as_ref()
            .map(|reference| resolver.resolve(reference, false))
            .transpose()
            .map(Option::flatten)
    }
}
