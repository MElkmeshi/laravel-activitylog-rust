use crate::{Error, Event, Events, Result};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Map, Value};
use std::{fmt, marker::PhantomData};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum Key {
    Integer(i64),
    String(String),
    Null,
}

impl From<i64> for Key {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
impl From<String> for Key {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}
impl From<&str> for Key {
    fn from(value: &str) -> Self {
        Self::String(value.into())
    }
}
impl fmt::Display for Key {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integer(value) => value.fmt(formatter),
            Self::String(value) => value.fmt(formatter),
            Self::Null => formatter.write_str("null"),
        }
    }
}

pub type Attributes = Map<String, Value>;

pub type ConnectionFactory = std::sync::Arc<dyn Fn() -> Result<Box<dyn Database>> + Send + Sync>;
pub struct DatabaseFactory(pub ConnectionFactory);

#[derive(Default)]
pub struct Connections {
    factories: std::sync::Mutex<std::collections::HashMap<String, ConnectionFactory>>,
}
impl Connections {
    pub fn register(&self, name: &str, factory: ConnectionFactory) -> Result<()> {
        let mut factories = self
            .factories
            .lock()
            .map_err(|error| Error::Backend(error.to_string()))?;
        if factories.contains_key(name) {
            return Err(Error::Duplicate(name.into()));
        }
        factories.insert(name.into(), factory);
        Ok(())
    }
    pub fn factory(&self, name: &str) -> Result<ConnectionFactory> {
        self.factories
            .lock()
            .map_err(|error| Error::Backend(error.to_string()))?
            .get(name)
            .cloned()
            .ok_or_else(|| Error::NotFound(format!("database connection {name}")))
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ColumnType {
    Text,
    Integer,
    Boolean,
    Json,
    /// Preserve integer and string polymorphic identifiers without coercion.
    Key,
}

#[derive(Debug, Clone)]
pub struct Column {
    pub name: String,
    pub kind: ColumnType,
    pub nullable: bool,
}

#[derive(Debug, Clone)]
pub struct Table {
    pub name: String,
    /// An integer, auto-generated `id` is implicit.
    pub columns: Vec<Column>,
    pub unique: Vec<Vec<String>>,
}

pub trait Migration {
    fn name(&self) -> &str;
    fn up(&self, database: &mut dyn Database) -> Result<()>;
}

#[derive(Debug, Clone, Default)]
pub struct Query {
    pub equals: Attributes,
    pub any_of: std::collections::BTreeMap<String, Vec<Value>>,
    pub before: Attributes,
    pub limit: Option<u32>,
    pub offset: u32,
}

/// Runs only after the outermost transaction commits. Savepoint rollback discards it.
pub type AfterCommit = Box<dyn FnOnce(&mut dyn Database) -> Result<()>>;

/// Minimal relational operations. Results are ordered by integer id ascending.
pub trait Database {
    fn create_table(&mut self, table: &Table) -> Result<()>;
    fn create_index(&mut self, table: &str, columns: &[&str]) -> Result<()>;
    fn create_keyed_table(&mut self, table: &Table, string_key: bool) -> Result<()>;
    fn insert_keyed(
        &mut self,
        table: &str,
        key: Option<&Key>,
        attributes: &Attributes,
    ) -> Result<Key>;
    fn update_keyed(&mut self, table: &str, key: &Key, attributes: &Attributes) -> Result<()>;
    fn delete_keyed(&mut self, table: &str, key: &Key) -> Result<()>;
    fn delete_where(&mut self, table: &str, query: &Query) -> Result<usize> {
        let rows = self.query(table, query)?;
        for row in &rows {
            let key = serde_json::from_value(
                row.get("id")
                    .cloned()
                    .ok_or_else(|| Error::Invalid("missing primary key".into()))?,
            )?;
            self.delete_keyed(table, &key)?;
        }
        Ok(rows.len())
    }
    fn find_keyed(&self, table: &str, key: &Key) -> Result<Option<Attributes>> {
        self.query(
            table,
            &Query {
                equals: Attributes::from_iter([("id".into(), serde_json::to_value(key)?)]),
                limit: Some(1),
                ..Query::default()
            },
        )
        .map(|mut rows| rows.pop())
    }
    fn insert(&mut self, table: &str, attributes: &Attributes) -> Result<i64>;
    fn find(&self, table: &str, id: i64) -> Result<Option<Attributes>>;
    fn query(&self, table: &str, query: &Query) -> Result<Vec<Attributes>>;
    fn update(&mut self, table: &str, id: i64, attributes: &Attributes) -> Result<()>;
    fn delete(&mut self, table: &str, id: i64) -> Result<()>;
    fn transaction(&mut self, work: &mut dyn FnMut(&mut dyn Database) -> Result<()>) -> Result<()>;
    fn transaction_level(&self) -> usize;
    /// Outside a transaction, execute immediately. Callback errors cannot undo a commit.
    fn after_commit(&mut self, callback: AfterCommit) -> Result<()>;
    /// Insert records in order. Call inside a transaction for atomicity.
    fn insert_many(&mut self, table: &str, records: &[Attributes]) -> Result<()> {
        for attributes in records {
            self.insert(table, attributes)?;
        }
        Ok(())
    }
    /// Apply each unapplied migration atomically, including its journal entry.
    fn migrate(&mut self, migrations: &[&dyn Migration]) -> Result<()>;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct ModelRef {
    pub kind: String,
    pub id: Key,
}

/// Serialize models as objects. Use `key`/`set_key` for string, UUID or ULID keys.
pub trait Model: Serialize + DeserializeOwned {
    const TABLE: &'static str;
    fn id(&self) -> Option<i64> {
        None
    }
    fn set_id(&mut self, _id: i64) {}
    fn key(&self) -> Option<Key> {
        self.id().map(Key::Integer)
    }
    fn set_key(&mut self, key: Key) -> Result<()> {
        match key {
            Key::Integer(id) => {
                self.set_id(id);
                Ok(())
            }
            Key::String(_) | Key::Null => Err(Error::Invalid(
                "string-key models must implement set_key".into(),
            )),
        }
    }
    fn generate_key(&self) -> Option<Key> {
        None
    }
    fn exists(&self) -> bool {
        self.id().is_some()
    }
    fn morph_class(&self) -> &str {
        Self::TABLE
    }
    fn fillable(&self) -> Vec<String> {
        Vec::new()
    }
    fn guarded(&self) -> Vec<String> {
        vec!["*".into()]
    }
    fn casts() -> Vec<crate::orm::AttributeCast> {
        Vec::new()
    }
    fn relations() -> Vec<crate::orm::Relation> {
        Vec::new()
    }
    fn soft_delete_column() -> &'static str {
        "deleted_at"
    }
    fn set_attribute(&mut self, name: &str, value: Value) -> Result<()> {
        let mut attributes = self.raw_attributes()?;
        attributes.insert(name.into(), value);
        *self = Self::hydrate(attributes)?;
        Ok(())
    }
    fn raw_attributes(&self) -> Result<Attributes> {
        serde_json::to_value(self)?
            .as_object()
            .cloned()
            .ok_or_else(|| Error::Invalid("models must serialize as objects".into()))
    }
    fn attributes(&self) -> Result<Attributes> {
        crate::orm::cast_attributes(self.raw_attributes()?, &Self::casts())
    }
    fn hydrate(attributes: Attributes) -> Result<Self> {
        Ok(serde_json::from_value(Value::Object(attributes))?)
    }
}

/// Explicit persistence in place of PHP inheritance, traits, and magic properties.
pub struct Models<'a, M> {
    database: &'a mut dyn Database,
    events: Option<&'a dyn Events>,
    runtime: Option<&'a dyn crate::Runtime>,
    model: PhantomData<M>,
}

impl<'a, M: Model> Models<'a, M> {
    pub fn new(database: &'a mut dyn Database, events: &'a dyn Events) -> Self {
        Self {
            database,
            events: Some(events),
            runtime: None,
            model: PhantomData,
        }
    }

    pub fn for_runtime(database: &'a mut dyn Database, runtime: &'a dyn crate::Runtime) -> Self {
        Self {
            database,
            events: None,
            runtime: Some(runtime),
            model: PhantomData,
        }
    }

    pub fn save(&mut self, model: &mut M) -> Result<()>
    where
        M: 'static,
    {
        let key = model.key().or_else(|| model.generate_key());
        let old = key
            .as_ref()
            .map(|key| self.database.find_keyed(M::TABLE, key))
            .transpose()?
            .flatten()
            .map(M::hydrate)
            .transpose()?;
        let mut attributes = model.raw_attributes()?;
        attributes.remove("id");
        let action = if old.is_some() || model.exists() {
            self.database
                .update_keyed(M::TABLE, key.as_ref().expect("loaded key"), &attributes)?;
            "updated"
        } else {
            model.set_key(
                self.database
                    .insert_keyed(M::TABLE, key.as_ref(), &attributes)?,
            )?;
            "created"
        };
        self.notify(model, action, old.as_ref())
    }

    pub fn find(&mut self, id: impl Into<Key>) -> Result<Option<M>>
    where
        M: 'static,
    {
        let model = self
            .database
            .find_keyed(M::TABLE, &id.into())?
            .map(M::hydrate)
            .transpose()?;
        if let Some(model) = &model {
            self.notify(model, "retrieved", None)?;
        }
        Ok(model)
    }

    pub fn query(&mut self, query: &Query) -> Result<Vec<M>>
    where
        M: 'static,
    {
        let models = self
            .database
            .query(M::TABLE, query)?
            .into_iter()
            .map(M::hydrate)
            .collect::<Result<Vec<_>>>()?;
        for model in &models {
            self.notify(model, "retrieved", None)?;
        }
        Ok(models)
    }

    pub fn delete(&mut self, model: &M) -> Result<()>
    where
        M: 'static,
    {
        let id = model
            .key()
            .ok_or_else(|| Error::Invalid("model is not persisted".into()))?;
        self.database.delete_keyed(M::TABLE, &id)?;
        self.notify(model, "deleted", None)
    }

    pub fn record_event(&mut self, model: &M, event: &str) -> Result<()>
    where
        M: 'static,
    {
        self.notify(model, event, None)
    }

    pub fn soft_delete(&mut self, model: &mut M, timestamp: i64) -> Result<()>
    where
        M: 'static,
    {
        self.set_deleted_at(model, Value::from(timestamp), "deleted")
    }
    pub fn restore(&mut self, model: &mut M) -> Result<()>
    where
        M: 'static,
    {
        self.set_deleted_at(model, Value::Null, "restored")
    }
    fn set_deleted_at(&mut self, model: &mut M, value: Value, event: &str) -> Result<()>
    where
        M: 'static,
    {
        let key = model
            .key()
            .ok_or_else(|| Error::Invalid("model must be persisted".into()))?;
        model.set_attribute(M::soft_delete_column(), value.clone())?;
        self.database.update_keyed(
            M::TABLE,
            &key,
            &Attributes::from_iter([(M::soft_delete_column().into(), value)]),
        )?;
        self.notify(model, event, None)
    }

    fn notify(&mut self, model: &M, event: &str, old: Option<&M>) -> Result<()>
    where
        M: 'static,
    {
        if let Some(events) = self.events {
            events.dispatch(&Event {
                name: format!("model.{}.{event}", M::TABLE),
                payload: serde_json::to_value(model)?,
            })?;
        }
        if let Some(runtime) = self.runtime {
            runtime
                .models()
                .notify(self.database, runtime, model, event, old)?;
        }
        Ok(())
    }
}
