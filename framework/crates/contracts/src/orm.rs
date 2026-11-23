//! Typed model registration, attributes, relationships and scoped authentication.
use crate::{
    Error, Result, Runtime,
    database::{Attributes, Database, Key, Model, ModelRef, Query},
};
use serde_json::{Value, json};
use std::{
    any::{Any, TypeId},
    collections::HashMap,
    sync::{Arc, Mutex},
};

pub type CustomCast = Arc<dyn Fn(&Value) -> Result<Value> + Send + Sync>;

#[derive(Clone)]
pub enum Cast {
    Boolean,
    Integer,
    Float,
    String,
    Json,
    /// Unix seconds or RFC3339 input; strftime output (RFC3339 when absent).
    DateTime(Option<String>),
    Enum(Vec<Value>),
    Custom(CustomCast),
}

#[derive(Clone)]
pub struct AttributeCast {
    pub attribute: String,
    pub cast: Cast,
}

pub fn cast_attributes(mut attributes: Attributes, casts: &[AttributeCast]) -> Result<Attributes> {
    for AttributeCast { attribute, cast } in casts {
        let Some(value) = attributes.get(attribute).filter(|value| !value.is_null()) else {
            continue;
        };
        let invalid = || Error::Invalid(format!("invalid cast for {attribute}: {value}"));
        let value = match cast {
            Cast::Boolean => match value {
                Value::Bool(value) => json!(value),
                Value::Number(value) => json!(value.as_f64().is_some_and(|number| number != 0.0)),
                Value::String(value)
                    if ["0", "1", "true", "false", ""].contains(&value.as_str()) =>
                {
                    json!(value == "1" || value == "true")
                }
                _ => return Err(invalid()),
            },
            Cast::Integer => json!(
                value
                    .as_i64()
                    .or_else(|| value.as_str()?.parse().ok())
                    .ok_or_else(invalid)?
            ),
            Cast::Float => json!(
                value
                    .as_f64()
                    .or_else(|| value.as_str()?.parse().ok())
                    .filter(|number| number.is_finite())
                    .ok_or_else(invalid)?
            ),
            Cast::String => match value {
                Value::String(_) => value.clone(),
                _ => json!(value.to_string()),
            },
            Cast::Json => match value {
                Value::String(value) => serde_json::from_str(value)?,
                _ => value.clone(),
            },
            Cast::Enum(variants) => {
                if !variants.contains(value) {
                    return Err(invalid());
                }
                value.clone()
            }
            Cast::Custom(callback) => callback(value)?,
            Cast::DateTime(format) => {
                let date = if let Some(seconds) = value.as_i64() {
                    jiff::Timestamp::from_second(seconds).map_err(|_| invalid())?
                } else {
                    value
                        .as_str()
                        .ok_or_else(invalid)?
                        .parse::<jiff::Timestamp>()
                        .map_err(|_| invalid())?
                };
                json!(match format {
                    Some(format) => jiff::fmt::strtime::format(format, date)
                        .map_err(|error| Error::Invalid(error.to_string()))?,
                    None => date.to_string(),
                })
            }
        };
        attributes.insert(attribute.clone(), value);
    }
    Ok(attributes)
}

#[derive(Clone)]
pub struct Relation {
    pub name: String,
    pub target: String,
    pub foreign_key: String,
    pub local_key: String,
    pub many: bool,
}

impl Relation {
    pub fn belongs_to(name: &str, target: &str, foreign_key: &str) -> Self {
        Self {
            name: name.into(),
            target: target.into(),
            foreign_key: "id".into(),
            local_key: foreign_key.into(),
            many: false,
        }
    }
    pub fn has_many(name: &str, target: &str, foreign_key: &str) -> Self {
        Self {
            name: name.into(),
            target: target.into(),
            foreign_key: foreign_key.into(),
            local_key: "id".into(),
            many: true,
        }
    }
}

type AttributeReader = Arc<dyn Fn(Attributes) -> Result<Attributes> + Send + Sync>;
type Observer = Arc<
    dyn Fn(&mut dyn Database, &dyn Runtime, &dyn Any, &str, Option<&dyn Any>) -> Result<()>
        + Send
        + Sync,
>;

#[derive(Clone)]
struct Registration {
    table: &'static str,
    attributes: AttributeReader,
    relations: Vec<Relation>,
    deleted_at: &'static str,
}

#[derive(Default, Clone)]
pub struct ModelRegistry {
    state: Arc<Mutex<ModelRegistryState>>,
}

#[derive(Default)]
struct ModelRegistryState {
    types: HashMap<String, Registration>,
    morphs: HashMap<TypeId, String>,
    observers: HashMap<TypeId, Vec<Observer>>,
}

fn normalized(name: &str) -> String {
    name.chars()
        .filter(|character| *character != '_')
        .flat_map(char::to_lowercase)
        .collect()
}

impl ModelRegistry {
    pub fn morph_class<M: Model + 'static>(&self) -> Option<String> {
        self.state
            .lock()
            .expect("model registry")
            .morphs
            .get(&TypeId::of::<M>())
            .cloned()
    }
    pub fn contains(&self, morph: &str) -> bool {
        self.state
            .lock()
            .expect("model registry")
            .types
            .contains_key(morph)
    }
    fn registered(&self, morph: &str) -> Result<Registration> {
        self.state
            .lock()
            .expect("model registry")
            .types
            .get(morph)
            .cloned()
            .ok_or_else(|| Error::NotFound(format!("model {morph}")))
    }
    pub fn register<M: Model + 'static>(&mut self, morph: &str) -> Result<()> {
        let registration = Registration {
            table: M::TABLE,
            attributes: Arc::new(|attributes| M::hydrate(attributes)?.attributes()),
            relations: M::relations(),
            deleted_at: M::soft_delete_column(),
        };
        let mut state = self.state.lock().expect("model registry");
        if state.types.contains_key(morph) || state.morphs.contains_key(&TypeId::of::<M>()) {
            return Err(Error::Duplicate(morph.into()));
        }
        state.morphs.insert(TypeId::of::<M>(), morph.into());
        state.types.insert(morph.into(), registration);
        Ok(())
    }

    pub fn observe<M: Model + 'static>(
        &mut self,
        callback: impl Fn(&mut dyn Database, &dyn Runtime, &M, &str, Option<&M>) -> Result<()>
        + Send
        + Sync
        + 'static,
    ) {
        self.state
            .lock()
            .expect("model registry")
            .observers
            .entry(TypeId::of::<M>())
            .or_default()
            .push(Arc::new(move |database, runtime, model, event, old| {
                callback(
                    database,
                    runtime,
                    model.downcast_ref::<M>().expect("registered model type"),
                    event,
                    old.map(|old| old.downcast_ref::<M>().expect("registered old model type")),
                )
            }));
    }

    pub fn notify<M: Model + 'static>(
        &self,
        database: &mut dyn Database,
        runtime: &dyn Runtime,
        model: &M,
        event: &str,
        old: Option<&M>,
    ) -> Result<()> {
        let observers = self
            .state
            .lock()
            .expect("model registry")
            .observers
            .get(&TypeId::of::<M>())
            .cloned()
            .unwrap_or_default();
        for observer in observers {
            observer(
                database,
                runtime,
                model,
                event,
                old.map(|old| old as &dyn Any),
            )?;
        }
        Ok(())
    }

    pub fn resolve(
        &self,
        database: &dyn Database,
        reference: &ModelRef,
        include_deleted: bool,
    ) -> Result<Option<Attributes>> {
        let registration = self.registered(&reference.kind)?;
        database
            .find_keyed(registration.table, &reference.id)?
            .filter(|attributes| {
                include_deleted
                    || attributes
                        .get(registration.deleted_at)
                        .is_none_or(Value::is_null)
            })
            .map(|attributes| (registration.attributes)(attributes))
            .transpose()
    }

    /// Resolves only requested paths, avoiding eager cycles in the relationship graph.
    pub fn related(
        &self,
        database: &dyn Database,
        kind: &str,
        attributes: &mut Attributes,
        paths: &[String],
    ) -> Result<()> {
        for path in paths {
            let Some((relation_name, rest)) = path.split_once('.') else {
                continue;
            };
            let registration = self.registered(kind)?;
            let Some(relation) = registration
                .relations
                .iter()
                .find(|relation| normalized(&relation.name) == normalized(relation_name))
            else {
                continue;
            };
            let target = self.registered(&relation.target)?;
            let rows = match attributes
                .get(&relation.local_key)
                .filter(|value| !value.is_null())
            {
                Some(key) => database.query(
                    target.table,
                    &Query {
                        equals: Attributes::from_iter([(
                            relation.foreign_key.clone(),
                            key.clone(),
                        )]),
                        limit: if relation.many { None } else { Some(1) },
                        ..Query::default()
                    },
                )?,
                None => Vec::new(),
            };
            let mut values = Vec::new();
            for row in rows {
                if row
                    .get(target.deleted_at)
                    .is_some_and(|value| !value.is_null())
                {
                    continue;
                }
                let mut row = (target.attributes)(row)?;
                self.related(database, &relation.target, &mut row, &[rest.into()])?;
                values.push(Value::Object(row));
            }
            let value = if relation.many {
                Value::Array(values)
            } else {
                values.pop().unwrap_or(Value::Null)
            };
            // Keep the requested spelling, matching the path consumed by package code.
            if let Some(Value::Object(existing)) = attributes.get_mut(relation_name) {
                if let Value::Object(value) = value {
                    existing.extend(value);
                }
            } else {
                attributes.insert(relation_name.into(), value);
            }
        }
        Ok(())
    }
}

#[derive(Default)]
pub struct Authentication {
    guards: Mutex<HashMap<String, (String, Option<Key>)>>,
}

impl Authentication {
    pub fn login(&self, guard: &str, model: &str, key: impl Into<Key>) {
        self.guards
            .lock()
            .expect("authentication state")
            .insert(guard.into(), (model.into(), Some(key.into())));
    }
    pub fn provider(&self, guard: &str, model: &str) {
        self.guards
            .lock()
            .expect("authentication state")
            .insert(guard.into(), (model.into(), None));
    }
    pub fn logout(&self, guard: &str) {
        if let Some((_, key)) = self
            .guards
            .lock()
            .expect("authentication state")
            .get_mut(guard)
        {
            *key = None;
        }
    }
    pub fn user(&self, guard: &str, key: Option<Key>) -> Option<ModelRef> {
        let guards = self.guards.lock().expect("authentication state");
        let (kind, current) = guards.get(guard)?;
        Some(ModelRef {
            kind: kind.clone(),
            id: key.or_else(|| current.clone())?,
        })
    }
}

pub type Terminating = Arc<dyn Fn(&dyn Runtime) -> Result<()> + Send + Sync>;

#[derive(Default)]
pub struct Lifecycle {
    callbacks: Vec<Terminating>,
}

impl Lifecycle {
    pub fn terminating(&mut self, callback: Terminating) {
        self.callbacks.push(callback);
    }
    pub fn terminate(&self, runtime: &dyn Runtime) -> Result<()> {
        let mut error = None;
        for callback in &self.callbacks {
            if let Err(failure) = callback(runtime)
                && error.is_none()
            {
                error = Some(failure);
            }
        }
        error.map_or(Ok(()), Err)
    }
}
