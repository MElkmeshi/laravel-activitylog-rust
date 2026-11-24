use crate::{Activity, ActivityQuery, SubjectResolver, activity::get_path};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use spatie_laravel_contracts::{
    Error, Result,
    database::{Attributes, Database, ModelRef},
};
use std::{
    sync::{Arc, Mutex, MutexGuard, OnceLock},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    #[serde(deserialize_with = "enabled_or_default")]
    pub enabled: bool,
    pub clean_after_days: u32,
    pub default_log_name: Option<String>,
    pub default_auth_driver: Option<String>,
    pub include_soft_deleted_subjects: bool,
    pub default_except_attributes: Vec<String>,
    pub table_name: String,
    pub database_connection: Option<String>,
    pub buffer: BufferConfig,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BufferConfig {
    pub enabled: bool,
}

fn enabled_or_default<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<bool, D::Error> {
    Ok(Option::<bool>::deserialize(deserializer)?.unwrap_or(true))
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            clean_after_days: 365,
            default_log_name: Some("default".into()),
            default_auth_driver: None,
            include_soft_deleted_subjects: false,
            default_except_attributes: Vec::new(),
            table_name: "activity_log".into(),
            database_connection: None,
            buffer: BufferConfig::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Causer {
    Model(ModelRef),
    Id(String),
}
impl From<ModelRef> for Causer {
    fn from(value: ModelRef) -> Self {
        Self::Model(value)
    }
}
impl From<i64> for Causer {
    fn from(value: i64) -> Self {
        Self::Id(value.to_string())
    }
}
impl From<String> for Causer {
    fn from(value: String) -> Self {
        Self::Id(value)
    }
}
impl From<&str> for Causer {
    fn from(value: &str) -> Self {
        Self::Id(value.into())
    }
}

pub type BeforeLogging = Arc<dyn Fn(&mut Activity) -> Result<()> + Send + Sync>;
pub type CauserResolver =
    Arc<dyn Fn(Option<&Causer>, Option<&str>) -> Result<Option<ModelRef>> + Send + Sync>;

/// Override individual stages, or replace saving entirely (for example, with a durable queue).
pub trait LogActivityAction: Send + Sync {
    fn resolve_description(
        &self,
        activity: &Activity,
        description: &str,
        subject: &Attributes,
        causer: &Attributes,
    ) -> Result<String> {
        static PLACEHOLDER: OnceLock<Regex> = OnceLock::new();
        let pattern = PLACEHOLDER
            .get_or_init(|| Regex::new(r":[a-zA-Z0-9._-]+").expect("constant expression"));
        let properties = &activity.properties;
        Ok(pattern
            .replace_all(description, |captures: &regex::Captures<'_>| {
                let token = captures[0].trim_end_matches('.');
                let suffix = &captures[0][token.len()..];
                let Some((root, path)) = token[1..].split_once('.') else {
                    return captures[0].to_owned();
                };
                let data = match root {
                    "properties" => properties,
                    "subject" => subject,
                    "causer" => causer,
                    _ => return captures[0].to_owned(),
                };
                match get_path(data, path) {
                    Some(Value::String(value)) => format!("{value}{suffix}"),
                    Some(Value::Number(value)) => format!("{value}{suffix}"),
                    Some(Value::Bool(value)) => {
                        format!("{}{suffix}", if *value { "1" } else { "" })
                    }
                    _ => captures[0].to_owned(),
                }
            })
            .into_owned())
    }
    fn transform_changes(&self, _activity: &mut Activity) -> Result<()> {
        Ok(())
    }
    fn save(
        &self,
        database: &mut dyn Database,
        table: &str,
        activity: &mut Activity,
    ) -> Result<()> {
        activity.id = Some(database.insert(table, &activity.attributes()?)?);
        Ok(())
    }
    fn save_many(
        &self,
        database: &mut dyn Database,
        table: &str,
        activities: &[Activity],
    ) -> Result<()> {
        let records = activities
            .iter()
            .map(Activity::attributes)
            .collect::<Result<Vec<_>>>()?;
        let mut start = 0;
        while start < records.len() {
            let length = records[start..]
                .iter()
                .take_while(|row| row.keys().eq(records[start].keys()))
                .count();
            database.insert_many(table, &records[start..start + length])?;
            start += length;
        }
        Ok(())
    }
}
pub struct DefaultLogAction;
impl LogActivityAction for DefaultLogAction {}

pub trait CleanActivityLogAction: Send + Sync {
    fn execute(
        &self,
        database: &mut dyn Database,
        table: &str,
        cutoff: i64,
        log: Option<&str>,
    ) -> Result<usize> {
        let query = spatie_laravel_contracts::database::Query {
            equals: log
                .map(|log| Attributes::from_iter([("log_name".into(), json!(log))]))
                .unwrap_or_default(),
            before: Attributes::from_iter([("created_at".into(), Activity::timestamp(cutoff)?)]),
            ..Default::default()
        };
        let mut count = 0;
        database.transaction(&mut |database| {
            count = database.delete_where(table, &query)?;
            Ok(())
        })?;
        Ok(count)
    }
}
pub struct DefaultCleanAction;
impl CleanActivityLogAction for DefaultCleanAction {}

struct State {
    enabled: bool,
    causer: Option<ModelRef>,
    resolver: Option<CauserResolver>,
    hooks: Vec<BeforeLogging>,
    pending: Vec<Activity>,
    flushing: bool,
}

/// Clone within one request/job to share state; construct a fresh instance for the next scope.
#[derive(Clone)]
pub struct ActivityLog {
    pub config: Config,
    state: Arc<Mutex<State>>,
    clock: Arc<dyn Fn() -> i64 + Send + Sync>,
    pub log_action: Arc<dyn LogActivityAction>,
    pub clean_action: Arc<dyn CleanActivityLogAction>,
    registry: Option<Arc<spatie_laravel_contracts::orm::ModelRegistry>>,
    target: Option<spatie_laravel_contracts::database::ConnectionFactory>,
}

impl Default for ActivityLog {
    fn default() -> Self {
        Self::new(Config::default())
    }
}

impl ActivityLog {
    pub fn new(config: Config) -> Self {
        let state = State {
            enabled: config.enabled,
            causer: None,
            resolver: None,
            hooks: Vec::new(),
            pending: Vec::new(),
            flushing: false,
        };
        Self {
            config,
            state: Arc::new(Mutex::new(state)),
            clock: Arc::new(|| {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .expect("clock before Unix epoch")
                    .as_secs()
                    .try_into()
                    .expect("timestamp fits i64")
            }),
            log_action: Arc::new(DefaultLogAction),
            clean_action: Arc::new(DefaultCleanAction),
            registry: None,
            target: None,
        }
    }
    fn state(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
    pub fn with_clock(mut self, clock: impl Fn() -> i64 + Send + Sync + 'static) -> Self {
        self.clock = Arc::new(clock);
        self
    }
    pub fn now(&self) -> i64 {
        (self.clock)()
    }
    pub fn with_connection_factory(
        mut self,
        factory: spatie_laravel_contracts::database::ConnectionFactory,
    ) -> Self {
        self.target = Some(factory);
        self
    }
    pub fn with_registry(
        mut self,
        registry: Arc<spatie_laravel_contracts::orm::ModelRegistry>,
    ) -> Self {
        self.registry = Some(registry);
        self
    }

    pub fn subject_from_database(
        &self,
        database: &dyn Database,
        activity: &Activity,
    ) -> Result<Option<Attributes>> {
        let Some(reference) = &activity.subject else {
            return Ok(None);
        };
        self.registry
            .as_ref()
            .ok_or_else(|| Error::NotFound("model registry".into()))?
            .resolve(
                database,
                reference,
                self.config.include_soft_deleted_subjects,
            )
    }

    pub fn causer_from_database(
        &self,
        database: &dyn Database,
        activity: &Activity,
    ) -> Result<Option<Attributes>> {
        let Some(reference) = &activity.causer else {
            return Ok(None);
        };
        self.registry
            .as_ref()
            .ok_or_else(|| Error::NotFound("model registry".into()))?
            .resolve(database, reference, false)
    }
    pub fn enable_logging(&self) {
        self.state().enabled = true;
    }
    pub fn disable_logging(&self) {
        self.state().enabled = false;
    }
    pub fn is_enabled(&self) -> bool {
        self.state().enabled
    }
    pub fn default_causer(&self, causer: Option<ModelRef>) {
        self.state().causer = causer;
    }
    pub fn resolve_using(&self, resolver: CauserResolver) {
        self.state().resolver = Some(resolver);
    }
    pub fn before_logging(&self, callback: BeforeLogging) {
        self.state().hooks.push(callback);
    }
    pub fn clear_before_logging_callbacks(&self) {
        self.state().hooks.clear();
    }
    pub fn pending_count(&self) -> usize {
        self.state().pending.len()
    }
    pub fn has_pending(&self) -> bool {
        self.pending_count() > 0
    }

    pub fn without_logging<T>(&self, callback: impl FnOnce() -> T) -> T {
        let previous = self.is_enabled();
        self.disable_logging();
        struct Restore<'a>(&'a ActivityLog, bool);
        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                self.0.state().enabled = self.1;
            }
        }
        let _restore = Restore(self, previous);
        callback()
    }

    pub fn with_causer<T>(&self, causer: Option<ModelRef>, callback: impl FnOnce() -> T) -> T {
        let previous = self.state().causer.clone();
        self.default_causer(causer);
        struct Restore<'a>(&'a ActivityLog, Option<ModelRef>);
        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                self.0.default_causer(self.1.take());
            }
        }
        let _restore = Restore(self, previous);
        callback()
    }

    pub fn resolve_causer(&self, input: Option<&Causer>) -> Result<Option<ModelRef>> {
        let (causer, resolver) = {
            let state = self.state();
            (state.causer.clone(), state.resolver.clone())
        };
        if causer.is_some() {
            return Ok(causer);
        }
        if let Some(resolver) = resolver {
            return resolver(input, self.config.default_auth_driver.as_deref());
        }
        match input {
            Some(Causer::Model(reference)) => Ok(Some(reference.clone())),
            Some(Causer::Id(id)) => Err(Error::NotFound(format!(
                "causer {id}: install an authentication resolver"
            ))),
            None => Ok(None),
        }
    }

    pub fn activity<'a>(&'a self, database: &'a mut dyn Database) -> PendingActivityLog<'a> {
        PendingActivityLog {
            logger: self,
            database,
            activity: Activity::new(self.config.default_log_name.clone(), self.now()),
            causer_set: false,
            subject_attributes: Attributes::new(),
            causer_attributes: Attributes::new(),
            subject_hook: None,
            model_hook: None,
        }
    }

    /// Flush at the end of each request/job, including failed jobs. Retains records on failure.
    pub fn flush(&self, database: &mut dyn Database) -> Result<usize> {
        if database.transaction_level() != 0 {
            return Err(Error::Invalid(
                "flush requires no active transaction".into(),
            ));
        }
        let pending = {
            let mut state = self.state();
            if state.flushing {
                return Err(Error::Invalid("buffer flush already in progress".into()));
            }
            if state.pending.is_empty() {
                return Ok(0);
            }
            state.flushing = true;
            std::mem::take(&mut state.pending)
        };
        struct Flush<'a> {
            logger: &'a ActivityLog,
            pending: Vec<Activity>,
        }
        impl Drop for Flush<'_> {
            fn drop(&mut self) {
                let mut state = self.logger.state();
                self.pending.append(&mut state.pending);
                state.pending = std::mem::take(&mut self.pending);
                state.flushing = false;
            }
        }
        let mut flush = Flush {
            logger: self,
            pending,
        };
        let count = flush.pending.len();
        database.transaction(&mut |database| {
            self.log_action
                .save_many(database, &self.config.table_name, &flush.pending)
        })?;
        flush.pending.clear();
        Ok(count)
    }

    pub fn clean(
        &self,
        database: &mut dyn Database,
        days: u32,
        log: Option<&str>,
    ) -> Result<usize> {
        if days == 0 {
            return Err(Error::Invalid("days must be a positive integer".into()));
        }
        let cutoff = self
            .now()
            .checked_sub(i64::from(days) * 86400)
            .ok_or_else(|| Error::Invalid("cutoff timestamp overflow".into()))?;
        self.clean_action
            .execute(database, &self.config.table_name, cutoff, log)
    }

    pub fn query(&self, database: &dyn Database, query: &ActivityQuery) -> Result<Vec<Activity>> {
        query.get(database, &self.config.table_name)
    }
    pub fn subject(
        &self,
        activity: &Activity,
        resolver: &dyn SubjectResolver,
    ) -> Result<Option<Attributes>> {
        activity.subject(resolver, self.config.include_soft_deleted_subjects)
    }
}

type ModelHook<'a> = Box<dyn Fn(&mut Activity) -> Result<()> + 'a>;

pub struct PendingActivityLog<'a> {
    pub(crate) logger: &'a ActivityLog,
    pub(crate) database: &'a mut dyn Database,
    pub(crate) activity: Activity,
    causer_set: bool,
    subject_attributes: Attributes,
    causer_attributes: Attributes,
    subject_hook: Option<BeforeLogging>,
    model_hook: Option<ModelHook<'a>>,
}

impl<'a> PendingActivityLog<'a> {
    pub fn performed_on(mut self, subject: ModelRef) -> Self {
        self.activity.subject = Some(subject);
        self.subject_attributes.clear();
        self.model_hook = None;
        self
    }
    pub fn on(self, subject: ModelRef) -> Self {
        self.performed_on(subject)
    }
    pub fn performed_on_model<M: crate::ActivityModel + 'static>(
        mut self,
        model: &'a M,
    ) -> Result<Self> {
        let mut snapshot = model.activity_snapshot()?;
        if let Some(morph) = self
            .logger
            .registry
            .as_ref()
            .and_then(|registry| registry.morph_class::<M>())
        {
            snapshot.reference.kind = morph;
        }
        self.activity.subject = Some(snapshot.reference);
        self.subject_attributes = snapshot.attributes;
        self.model_hook = Some(Box::new(move |activity| {
            let event = activity.event.clone().unwrap_or_default();
            model.before_activity_logged(activity, &event)
        }));
        Ok(self)
    }
    pub fn caused_by_model<M: crate::Model + 'static>(mut self, model: &M) -> Result<Self> {
        let attributes = model.attributes()?;
        let kind = self
            .logger
            .registry
            .as_ref()
            .and_then(|registry| registry.morph_class::<M>())
            .unwrap_or_else(|| crate::Model::morph_class(model).into());
        let reference = ModelRef {
            kind,
            id: model.key().unwrap_or(crate::Key::Null),
        };
        self = self.caused_by(reference.clone())?;
        if self.activity.causer.as_ref() == Some(&reference) {
            self.causer_attributes = attributes;
        }
        Ok(self)
    }
    pub fn caused_by(mut self, causer: impl Into<Causer>) -> Result<Self> {
        let causer = causer.into();
        self.activity.causer = self.logger.resolve_causer(Some(&causer))?;
        self.causer_attributes.clear();
        if matches!(causer, Causer::Id(_))
            && let Some(registry) = &self.logger.registry
            && let Some(reference) = &mut self.activity.causer
        {
            let resolved = registry
                .resolve(self.database, reference, false)?
                .ok_or_else(|| Error::NotFound(format!("causer {}", reference.id)))?;
            reference.id = serde_json::from_value(
                resolved
                    .get("id")
                    .cloned()
                    .ok_or_else(|| Error::Invalid("causer primary key".into()))?,
            )?;
            self.causer_attributes = resolved;
        }
        self.causer_set = true;
        Ok(self)
    }
    pub fn by(self, causer: impl Into<Causer>) -> Result<Self> {
        self.caused_by(causer)
    }
    pub fn caused_by_anonymous(mut self) -> Self {
        self.activity.causer = None;
        self.causer_attributes.clear();
        self.causer_set = true;
        self
    }
    pub fn by_anonymous(self) -> Self {
        self.caused_by_anonymous()
    }
    pub fn event(mut self, event: impl Into<String>) -> Self {
        self.activity.event = Some(event.into());
        self
    }
    pub fn with_changes(mut self, changes: Attributes) -> Self {
        self.activity.attribute_changes = changes;
        self
    }
    pub fn with_properties(mut self, properties: Attributes) -> Self {
        self.activity.properties = properties;
        self
    }
    pub fn with_property(mut self, key: impl Into<String>, value: impl Into<Value>) -> Self {
        self.activity.properties.insert(key.into(), value.into());
        self
    }
    pub fn created_at(mut self, timestamp: i64) -> Self {
        self.activity.created_at = Some(timestamp);
        self
    }
    pub fn use_log(mut self, log: Option<String>) -> Self {
        self.activity.log_name = log;
        self
    }
    pub fn in_log(self, log: impl Into<String>) -> Self {
        self.use_log(Some(log.into()))
    }
    pub fn subject_attributes(mut self, attributes: Attributes) -> Self {
        self.subject_attributes = attributes;
        self
    }
    pub fn causer_attributes(mut self, attributes: Attributes) -> Self {
        self.causer_attributes = attributes;
        self
    }
    pub fn before_activity_logged(mut self, hook: BeforeLogging) -> Self {
        self.subject_hook = Some(hook);
        self
    }
    pub fn when(self, condition: bool, callback: impl FnOnce(Self) -> Self) -> Self {
        if condition { callback(self) } else { self }
    }
    fn default_causer(&mut self) -> Result<()> {
        if !self.causer_set {
            self.activity.causer = self.logger.resolve_causer(None)?;
            self.causer_set = true;
        }
        Ok(())
    }
    pub fn tap(mut self, callback: impl FnOnce(&mut Activity) -> Result<()>) -> Result<Self> {
        self.default_causer()?;
        callback(&mut self.activity)?;
        Ok(self)
    }

    fn prepare(
        &mut self,
        description: &str,
        model_hook: impl FnOnce(&mut Activity) -> Result<()>,
    ) -> Result<()> {
        self.default_causer()?;
        if let Some(registry) = &self.logger.registry {
            for (reference, attributes) in [
                (&mut self.activity.subject, &mut self.subject_attributes),
                (&mut self.activity.causer, &mut self.causer_attributes),
            ] {
                if let Some(reference) = reference
                    && registry.contains(&reference.kind)
                    && let Some(resolved) = registry.resolve(self.database, reference, true)?
                {
                    if let Some(id) = resolved.get("id") {
                        reference.id = serde_json::from_value(id.clone())?;
                    }
                    let mut resolved = resolved;
                    resolved.extend(attributes.clone());
                    *attributes = resolved;
                }
            }
        }
        for (reference, attributes) in [
            (&self.activity.subject, &mut self.subject_attributes),
            (&self.activity.causer, &mut self.causer_attributes),
        ] {
            if let Some(reference) = reference {
                attributes.entry("id").or_insert(json!(reference.id));
                attributes.entry("type").or_insert(json!(reference.kind));
            }
        }
        let description = if self.activity.description.is_empty() {
            description
        } else {
            &self.activity.description
        };
        self.activity.description = self.logger.log_action.resolve_description(
            &self.activity,
            description,
            &self.subject_attributes,
            &self.causer_attributes,
        )?;
        self.logger
            .log_action
            .transform_changes(&mut self.activity)?;
        model_hook(&mut self.activity)?;
        if let Some(hook) = &self.model_hook {
            hook(&mut self.activity)?;
        }
        if let Some(hook) = &self.subject_hook {
            hook(&mut self.activity)?;
        }
        let hooks = self.logger.state().hooks.clone();
        for hook in hooks {
            hook(&mut self.activity)?;
        }
        Ok(())
    }

    pub fn log(self, description: impl AsRef<str>) -> Result<Option<Activity>> {
        self.log_with_hook(description, |_| Ok(()))
    }

    pub(crate) fn log_with_hook(
        mut self,
        description: impl AsRef<str>,
        model_hook: impl FnOnce(&mut Activity) -> Result<()>,
    ) -> Result<Option<Activity>> {
        if !self.logger.is_enabled() {
            return Ok(None);
        }
        self.prepare(description.as_ref(), model_hook)?;
        if let Some(factory) = &self.logger.target {
            if self.database.transaction_level() == 0 {
                if self.logger.config.buffer.enabled {
                    self.logger.state().pending.push(self.activity.clone());
                } else {
                    self.logger.log_action.save(
                        &mut *factory()?,
                        &self.logger.config.table_name,
                        &mut self.activity,
                    )?;
                }
            } else {
                let factory = factory.clone();
                let logger = self.logger.clone();
                let activity = self.activity.clone();
                self.database.after_commit(Box::new(move |_| {
                    logger.activity(&mut *factory()?).save_prepared(activity)
                }))?;
            }
        } else if self.logger.config.buffer.enabled {
            let logger = self.logger.clone();
            let activity = self.activity.clone();
            self.database.after_commit(Box::new(move |_| {
                logger.state().pending.push(activity);
                Ok(())
            }))?;
        } else {
            self.logger.log_action.save(
                self.database,
                &self.logger.config.table_name,
                &mut self.activity,
            )?;
        }
        Ok(Some(self.activity))
    }

    /// Defer a write to a different audit connection until the subject connection commits.
    /// The callback owns its target connection; returned activity is an unpersisted snapshot.
    pub fn log_after_commit(
        self,
        description: impl AsRef<str>,
        target: impl FnOnce(Activity) -> Result<()> + 'static,
    ) -> Result<Option<Activity>> {
        self.log_after_commit_with_hook(description, |_| Ok(()), target)
    }

    pub(crate) fn log_after_commit_with_hook(
        mut self,
        description: impl AsRef<str>,
        model_hook: impl FnOnce(&mut Activity) -> Result<()>,
        target: impl FnOnce(Activity) -> Result<()> + 'static,
    ) -> Result<Option<Activity>> {
        if !self.logger.is_enabled() {
            return Ok(None);
        }
        self.prepare(description.as_ref(), model_hook)?;
        let activity = self.activity.clone();
        self.database
            .after_commit(Box::new(move |_| target(activity)))?;
        Ok(Some(self.activity))
    }

    /// Persist an already prepared activity without rerunning hooks or placeholder resolution.
    pub fn save_prepared(self, mut activity: Activity) -> Result<()> {
        if self.logger.config.buffer.enabled {
            let logger = self.logger.clone();
            return self.database.after_commit(Box::new(move |_| {
                logger.state().pending.push(activity);
                Ok(())
            }));
        }
        self.logger
            .log_action
            .save(self.database, &self.logger.config.table_name, &mut activity)
    }
}
