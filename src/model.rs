use crate::{Activity, ActivityLog, ActivityQuery, activity::get_path};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use spatie_laravel_contracts::{
    Error, Event, Events, Result,
    database::{Attributes, Database, Key, Model, ModelRef},
};
use std::{collections::BTreeSet, marker::PhantomData, rc::Rc, sync::Arc};

pub type EventDescription = Arc<dyn Fn(&str) -> String + Send + Sync>;
pub type ActivitySink = Rc<dyn Fn(Activity) -> Result<()>>;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LogOptions {
    pub log_name: Option<String>,
    pub log_empty_changes: bool,
    pub log_fillable: bool,
    pub log_only_dirty: bool,
    pub log_unguarded: bool,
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
            log_fillable: false,
            log_only_dirty: false,
            log_unguarded: false,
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
    pub fn log_fillable(mut self) -> Self {
        self.log_fillable = true;
        self
    }
    pub fn dont_log_fillable(mut self) -> Self {
        self.log_fillable = false;
        self
    }
    pub fn log_unguarded(mut self) -> Self {
        self.log_unguarded = true;
        self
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
    pub fn log_only(mut self, attributes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.log_attributes = attributes.into_iter().map(Into::into).collect();
        self
    }
    pub fn log_except(mut self, attributes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.log_except_attributes = attributes.into_iter().map(Into::into).collect();
        self
    }
    pub fn dont_log_if_attributes_changed_only(
        mut self,
        attributes: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.dont_log_if_attributes_changed_only = attributes.into_iter().map(Into::into).collect();
        self
    }
    pub fn use_attribute_raw_values(
        mut self,
        attributes: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.attribute_raw_values = attributes.into_iter().map(Into::into).collect();
        self
    }
    pub fn set_description_for_event(
        mut self,
        callback: impl Fn(&str) -> String + Send + Sync + 'static,
    ) -> Self {
        self.description_for_event = Some(Arc::new(callback));
        self
    }

    pub fn attributes_to_be_logged(
        &self,
        snapshot: &ModelSnapshot,
        default_except: &[String],
    ) -> Vec<String> {
        let mut attributes = BTreeSet::new();
        if self.log_fillable {
            attributes.extend(snapshot.fillable.clone());
        }
        if self.log_unguarded && !snapshot.guarded.iter().any(|name| name == "*") {
            attributes.extend(
                snapshot
                    .attributes
                    .keys()
                    .filter(|name| !snapshot.guarded.contains(name))
                    .cloned(),
            );
        }
        for name in &self.log_attributes {
            if name == "*" {
                attributes.extend(snapshot.attributes.keys().cloned());
            } else {
                attributes.insert(name.clone());
            }
        }
        attributes.retain(|name| {
            !self.log_except_attributes.contains(name) && !default_except.contains(name)
        });
        attributes.into_iter().collect()
    }

    fn extract(&self, snapshot: &ModelSnapshot, names: &[String]) -> Attributes {
        let mut result = Attributes::new();
        for name in names {
            let attributes = if self.attribute_raw_values.contains(name) {
                &snapshot.raw_attributes
            } else {
                &snapshot.attributes
            };
            if name.contains("->") {
                let path = name.replace("->", ".");
                let value = get_path(attributes, &path).cloned().unwrap_or(Value::Null);
                set_path(&mut result, &path, value);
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
        default_except: &[String],
    ) -> Attributes {
        let names = self.attributes_to_be_logged(new, default_except);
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
        set_path(
            nested.as_object_mut().expect("object assigned above"),
            rest,
            value,
        );
    } else {
        attributes.insert(path.into(), value);
    }
}

/// Serialized accessor/cast/related values and raw persistence values are kept separate.
#[derive(Debug, Clone)]
pub struct ModelSnapshot {
    pub reference: ModelRef,
    pub attributes: Attributes,
    pub raw_attributes: Attributes,
    pub fillable: Vec<String>,
    /// An empty list means unguarded, `*` means fully guarded.
    pub guarded: Vec<String>,
}

pub trait ActivityModel: Model {
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
    }
    fn events_to_be_recorded(&self) -> Vec<String> {
        vec![
            "created".into(),
            "updated".into(),
            "deleted".into(),
            "restored".into(),
        ]
    }
    fn activity_logging_enabled(&self) -> bool {
        true
    }
    fn morph_class(&self) -> &str {
        Model::morph_class(self)
    }
    fn deleted_at_column(&self) -> &str {
        "deleted_at"
    }
    /// Override to supply accessor values, related model data, fillable and guarded metadata.
    fn activity_snapshot(&self) -> Result<ModelSnapshot> {
        let raw_attributes = self.raw_attributes()?;
        Ok(ModelSnapshot {
            reference: ModelRef {
                kind: ActivityModel::morph_class(self).into(),
                id: self.key().unwrap_or(Key::Null),
            },
            raw_attributes,
            attributes: self.attributes()?,
            fillable: self.fillable(),
            guarded: self.guarded(),
        })
    }
    fn before_activity_logged(&self, _activity: &mut Activity, _event: &str) -> Result<()> {
        Ok(())
    }
}

/// Opt-in persistence boundary. Writes outside this repository are intentionally not observed.
pub struct LoggedModels<'a, M> {
    database: &'a mut dyn Database,
    logger: &'a ActivityLog,
    events: Option<&'a dyn Events>,
    sink: Option<ActivitySink>,
    enabled: bool,
    registry: Option<&'a spatie_laravel_contracts::orm::ModelRegistry>,
    model: PhantomData<M>,
}

impl<'a, M: ActivityModel + 'static> LoggedModels<'a, M> {
    pub fn new(database: &'a mut dyn Database, logger: &'a ActivityLog) -> Self {
        Self {
            database,
            logger,
            events: None,
            sink: None,
            enabled: true,
            registry: None,
            model: PhantomData,
        }
    }
    pub fn with_events(mut self, events: &'a dyn Events) -> Self {
        self.events = Some(events);
        self
    }
    pub fn with_registry(
        mut self,
        registry: &'a spatie_laravel_contracts::orm::ModelRegistry,
    ) -> Self {
        self.registry = Some(registry);
        self
    }
    /// Route prepared activities to another connection after the subject commits.
    pub fn with_activity_sink(mut self, sink: ActivitySink) -> Self {
        self.sink = Some(sink);
        self
    }
    pub fn disable_logging(&mut self) {
        self.enabled = false;
    }
    pub fn enable_logging(&mut self) {
        self.enabled = true;
    }
    fn load(&self, id: &Key) -> Result<Option<M>> {
        self.database
            .find_keyed(M::TABLE, id)?
            .map(M::hydrate)
            .transpose()
    }

    pub fn find(&mut self, id: impl Into<Key>) -> Result<Option<M>> {
        let model = self.load(&id.into())?;
        if let Some(model) = &model {
            self.record_event(model, "retrieved", None)?;
        }
        Ok(model)
    }

    pub fn save(&mut self, model: &mut M) -> Result<Option<Activity>> {
        let key = model.key().or_else(|| model.generate_key());
        let old = key.as_ref().map(|id| self.load(id)).transpose()?.flatten();
        let mut attributes = model.raw_attributes()?;
        attributes.remove("id");
        let event = if old.is_some() || model.exists() {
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
        self.dispatch(model, event)?;
        self.record_event(model, event, old.as_ref())
    }

    pub fn delete(&mut self, model: &M) -> Result<Option<Activity>> {
        let id = model
            .key()
            .ok_or_else(|| Error::Invalid("model must be persisted".into()))?;
        self.database.delete_keyed(M::TABLE, &id)?;
        self.dispatch(model, "deleted")?;
        self.record_event(model, "deleted", None)
    }

    pub fn soft_delete(&mut self, model: &mut M) -> Result<Option<Activity>> {
        self.set_deleted_at(model, json!(self.logger.now()), "deleted")
    }
    pub fn restore(&mut self, model: &mut M) -> Result<Option<Activity>> {
        self.set_deleted_at(model, Value::Null, "restored")
    }
    fn set_deleted_at(
        &mut self,
        model: &mut M,
        value: Value,
        event: &str,
    ) -> Result<Option<Activity>> {
        let id = model
            .key()
            .ok_or_else(|| Error::Invalid("model must be persisted".into()))?;
        let mut row = self
            .database
            .find_keyed(M::TABLE, &id)?
            .ok_or_else(|| Error::NotFound(format!("{}:{id}", M::TABLE)))?;
        row.insert(model.deleted_at_column().into(), value);
        let updated: M = serde_json::from_value(Value::Object(row.clone()))?;
        row.remove("id");
        self.database.update_keyed(M::TABLE, &id, &row)?;
        *model = updated;
        self.dispatch(model, event)?;
        self.record_event(model, event, None)
    }

    fn dispatch(&self, model: &M, event: &str) -> Result<()> {
        if let Some(events) = self.events {
            events.dispatch(&Event {
                name: format!("model.{}.{event}", M::TABLE),
                payload: serde_json::to_value(model)?,
            })?;
        }
        Ok(())
    }

    pub fn record_event(
        &mut self,
        model: &M,
        event: &str,
        old: Option<&M>,
    ) -> Result<Option<Activity>> {
        if !self.enabled
            || !model.activity_logging_enabled()
            || !self.logger.is_enabled()
            || !model
                .events_to_be_recorded()
                .iter()
                .any(|name| name == event)
        {
            return Ok(None);
        }
        let options = model.get_activitylog_options();
        let mut snapshot = model.activity_snapshot()?;
        let mut old = old.map(ActivityModel::activity_snapshot).transpose()?;
        if let Some(registry) = self.registry {
            if let Some(morph) = registry.morph_class::<M>() {
                snapshot.reference.kind = morph.clone();
                if let Some(old) = &mut old {
                    old.reference.kind = morph;
                }
            }
            let names = options
                .attributes_to_be_logged(&snapshot, &self.logger.config.default_except_attributes);
            registry.related(
                self.database,
                &snapshot.reference.kind,
                &mut snapshot.attributes,
                &names,
            )?;
            if let Some(old) = &mut old {
                registry.related(
                    self.database,
                    &old.reference.kind,
                    &mut old.attributes,
                    &names,
                )?;
            }
        }
        if event == "created" || event == "updated" {
            if let Some(old) = &old {
                let column = model.deleted_at_column();
                if old
                    .raw_attributes
                    .get(column)
                    .is_some_and(|value| !value.is_null())
                    && snapshot.raw_attributes.get(column) == Some(&Value::Null)
                {
                    return Ok(None);
                }
            }
            let dirty = snapshot.raw_attributes.iter().any(|(name, value)| {
                !options.dont_log_if_attributes_changed_only.contains(name)
                    && old.as_ref().and_then(|old| old.raw_attributes.get(name)) != Some(value)
            });
            if !dirty {
                return Ok(None);
            }
        }
        let description = options
            .description_for_event
            .as_ref()
            .map_or_else(|| event.to_owned(), |callback| callback(event));
        if description.is_empty() {
            return Ok(None);
        }
        let changes = options.changes(
            event,
            &snapshot,
            old.as_ref(),
            &self.logger.config.default_except_attributes,
        );
        if !options.log_empty_changes
            && changes.values().all(|value| {
                value
                    .as_object()
                    .is_none_or(|attributes| attributes.is_empty())
            })
        {
            return Ok(None);
        }
        let mut pending = self
            .logger
            .activity(self.database)
            .performed_on(snapshot.reference)
            .subject_attributes(snapshot.attributes)
            .event(event)
            .with_changes(changes);
        if let Some(name) = &options.log_name {
            pending = pending.in_log(name);
        }
        if let Some(sink) = self.sink.clone() {
            return pending.log_after_commit_with_hook(
                description,
                |activity| model.before_activity_logged(activity, event),
                move |activity| sink(activity),
            );
        }
        pending.log_with_hook(description, |activity| {
            model.before_activity_logged(activity, event)
        })
    }

    pub fn activities_as_subject(&self, model: &M) -> Result<Vec<Activity>> {
        let mut reference = model.activity_snapshot()?.reference;
        if let Some(morph) = self
            .registry
            .and_then(|registry| registry.morph_class::<M>())
        {
            reference.kind = morph;
        }
        self.logger.query(
            self.database,
            &ActivityQuery::default().for_subject(reference),
        )
    }
    pub fn activities_as_causer(&self, model: &M) -> Result<Vec<Activity>> {
        let mut reference = model.activity_snapshot()?.reference;
        if let Some(morph) = self
            .registry
            .and_then(|registry| registry.morph_class::<M>())
        {
            reference.kind = morph;
        }
        self.logger.query(
            self.database,
            &ActivityQuery::default().caused_by(reference),
        )
    }
}
