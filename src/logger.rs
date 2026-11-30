use crate::{
    Activity, ActivityDraft, ActivityModel, ActivityQuery, Attributes, Config, Error, Model,
    ModelRef, Result, activity::get_path,
};
use laravel::{db, time::Timestamp};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    marker::PhantomData,
    sync::{Arc, Mutex, MutexGuard, OnceLock},
};

/// Logger for the package's standard activity model.
pub type ActivityLog = ModelActivityLog<Activity>;

/// A native activity model. Override insertion to use custom columns, casts or model hooks.
pub trait ActivityRecord: Model<Key = i64> {
    fn insert_activity(
        config: &Config,
        activity: &ActivityDraft,
    ) -> impl std::future::Future<Output = Result<i64>> + Send;

    /// Override to apply an application retention policy to both the API and console command.
    fn clean_activities(
        config: &Config,
        cutoff: Timestamp,
        log: Option<&str>,
    ) -> impl std::future::Future<Output = Result<u64>> + Send {
        async move {
            let mut query = db::table(config.table_name.clone());
            if let Some(connection) = &config.database_connection {
                query = query.connection(connection.clone());
            }
            query = query.filter(db::col("created_at").lt(cutoff));
            if let Some(log) = log {
                query = query.filter(db::col("log_name").eq(log.to_owned()));
            }
            Ok(query.delete().await?)
        }
    }
}

impl ActivityRecord for Activity {
    async fn insert_activity(config: &Config, activity: &ActivityDraft) -> Result<i64> {
        let mut query = db::table(config.table_name.clone());
        if let Some(connection) = &config.database_connection {
            query = query.connection(connection.clone());
        }
        Ok(query.insert_get_id(activity.values()?, "id").await?)
    }
}

pub type BeforeLogging = Arc<dyn Fn(&mut ActivityDraft) -> Result<()> + Send + Sync>;

struct State {
    enabled: bool,
    causer: Option<ModelRef>,
    hooks: Vec<BeforeLogging>,
    pending: Vec<ActivityDraft>,
}

/// Construct per request/job. Clones share overrides and an optional explicit-flush buffer.
#[derive(Clone)]
pub struct ModelActivityLog<M: ActivityRecord> {
    pub config: Config,
    state: Arc<Mutex<State>>,
    flush_lock: Arc<tokio::sync::Mutex<()>>,
    model: PhantomData<M>,
}

impl Default for ActivityLog {
    fn default() -> Self {
        Self::new(Config::default())
    }
}

impl<M: ActivityRecord> ModelActivityLog<M> {
    /// Use this native model's table and connection unless application config overrides them.
    pub fn for_model(mut config: Config) -> Self {
        if config.table_name == Config::default().table_name {
            config.table_name = M::META.table.into();
        }
        if config.database_connection.is_none() {
            config.database_connection = M::META.connection.map(str::to_owned);
        }
        Self::new(config)
    }

    pub fn new(config: Config) -> Self {
        Self {
            state: Arc::new(Mutex::new(State {
                enabled: config.enabled,
                causer: None,
                hooks: Vec::new(),
                pending: Vec::new(),
            })),
            config,
            flush_lock: Arc::new(tokio::sync::Mutex::new(())),
            model: PhantomData,
        }
    }
    fn state(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
    pub(crate) fn table(&self) -> db::Builder {
        let query = db::table(self.config.table_name.clone());
        match &self.config.database_connection {
            Some(name) => query.connection(name.clone()),
            None => query,
        }
    }
    fn connection(&self) -> laravel::Result<db::AnyConnection> {
        match &self.config.database_connection {
            Some(name) => db::connection(name),
            None => db::default_connection(),
        }
    }
    pub fn enable_logging(&self) {
        self.state().enabled = true;
    }
    pub fn disable_logging(&self) {
        self.state().enabled = false;
    }
    pub fn is_enabled(&self) -> bool {
        self.state().enabled && crate::scope::enabled()
    }
    pub fn default_causer(&self, causer: Option<ModelRef>) {
        self.state().causer = causer;
    }
    pub fn before_logging(&self, hook: BeforeLogging) {
        self.state().hooks.push(hook);
    }
    pub fn clear_before_logging_callbacks(&self) {
        self.state().hooks.clear();
    }
    pub fn pending_count(&self) -> usize {
        self.state().pending.len()
    }
    pub fn has_pending(&self) -> bool {
        self.pending_count() != 0
    }

    pub fn activity(&self) -> PendingActivityLog<'_, M> {
        let now = laravel::now().timestamp();
        PendingActivityLog {
            logger: self,
            activity: ActivityDraft {
                log_name: self.config.default_log_name.clone(),
                description: String::new(),
                subject: None,
                causer: self.state().causer.clone(),
                event: None,
                attribute_changes: Attributes::new(),
                properties: Attributes::new(),
                created_at: now,
                updated_at: now,
                extra: Attributes::new(),
            },
            subject_attributes: Attributes::new(),
            causer_attributes: Attributes::new(),
            causer_explicit: false,
        }
    }
    pub async fn query(&self, query: &ActivityQuery) -> Result<Vec<M>> {
        query.get(self.table()).await
    }

    /// Delete strictly older timestamps; a record exactly at the cutoff survives.
    pub async fn clean(&self, days: u32, log: Option<&str>) -> Result<u64> {
        if days == 0 {
            return Err(Error::Invalid("days must be a positive integer".into()));
        }
        let cutoff = laravel::now()
            .checked_sub(laravel::time::SignedDuration::from_secs(
                i64::from(days) * 86400,
            ))
            .map_err(|e| Error::Invalid(e.to_string()))?;
        M::clean_activities(&self.config, cutoff.timestamp(), log).await
    }

    async fn insert(&self, activity: &ActivityDraft) -> Result<i64> {
        M::insert_activity(&self.config, activity).await
    }

    async fn save(&self, activity: ActivityDraft) -> Result<Option<i64>> {
        if self.config.buffer.enabled {
            let logger = self.clone();
            db::after_commit(move || async move {
                logger.state().pending.push(activity);
                Ok(())
            })
            .await?;
            return Ok(None);
        }
        if self.config.database_connection.is_some() {
            let logger = self.clone();
            // This is also safe outside a transaction: the framework runs it immediately.
            db::after_commit(move || async move {
                logger.insert(&activity).await?;
                Ok(())
            })
            .await?;
            return Ok(None);
        }
        self.insert(&activity).await.map(Some)
    }

    /// Flush a request/job's buffer. Inside a transaction, defer until commit and return zero.
    /// A rollback discards the flush request. Errors retain the buffer for retry.
    /// Cancellation also retains it; if cancellation races a commit, inspect the database before retrying.
    pub async fn flush(&self) -> Result<usize> {
        let logger = self.clone();
        let count = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let result = count.clone();
        db::after_commit(move || async move {
            result.store(
                logger.flush_committed().await?,
                std::sync::atomic::Ordering::Relaxed,
            );
            Ok(())
        })
        .await?;
        Ok(count.load(std::sync::atomic::Ordering::Relaxed))
    }

    async fn flush_committed(&self) -> Result<usize> {
        let _guard = self.flush_lock.lock().await;
        let pending = self.state().pending.clone();
        if pending.is_empty() {
            return Ok(0);
        }
        let connection = self.connection()?;
        connection
            .transaction(async |_| {
                for activity in &pending {
                    self.insert(activity).await?;
                }
                Ok(())
            })
            .await?;
        self.state().pending.drain(..pending.len());
        Ok(pending.len())
    }

    /// Log a native model event. Ordinary users register observers instead of calling this.
    pub async fn record_event<N: ActivityModel>(
        &self,
        model: &N,
        event: &str,
        old: Option<&crate::ModelSnapshot>,
    ) -> Result<Option<i64>> {
        if !self.is_enabled()
            || !model.activity_logging_enabled()
            || !model.events_to_be_recorded().iter().any(|e| e == event)
        {
            return Ok(None);
        }
        let options = model.get_activitylog_options();
        let snapshot = model.activity_snapshot()?;
        if event == "updated"
            && let Some(old) = old
        {
            let dirty = snapshot.raw_attributes.iter().any(|(name, value)| {
                !options.dont_log_if_attributes_changed_only.contains(name)
                    && old.raw_attributes.get(name) != Some(value)
            });
            if !dirty {
                return Ok(None);
            }
        }
        let description = options
            .description_for_event
            .as_ref()
            .map_or_else(|| event.to_owned(), |f| f(event));
        if description.is_empty() {
            return Ok(None);
        }
        let changes = options.changes(
            event,
            &snapshot,
            old,
            &self.config.default_except_attributes,
        );
        if !options.log_empty_changes
            && changes
                .values()
                .all(|v| v.as_object().is_none_or(|m| m.is_empty()))
        {
            return Ok(None);
        }
        let mut pending = self
            .activity()
            .performed_on(snapshot.reference)
            .subject_attributes(snapshot.attributes)
            .event(event)
            .with_changes(changes);
        if let Some(name) = options.log_name {
            pending = pending.in_log(name);
        }
        pending
            .log_with_hook(description, |activity| {
                model.before_activity_logged(activity, event)
            })
            .await
    }
}

/// A fluent log operation. `log().await` returns the inserted ID, or None when disabled/deferred.
pub struct PendingActivityLog<'a, M: ActivityRecord = Activity> {
    logger: &'a ModelActivityLog<M>,
    activity: ActivityDraft,
    subject_attributes: Attributes,
    causer_attributes: Attributes,
    causer_explicit: bool,
}

impl<M: ActivityRecord> PendingActivityLog<'_, M> {
    pub fn performed_on(mut self, subject: ModelRef) -> Self {
        self.activity.subject = Some(subject);
        self.subject_attributes.clear();
        self
    }
    pub fn on(self, subject: ModelRef) -> Self {
        self.performed_on(subject)
    }
    pub fn performed_on_model<N: Model + Serialize>(self, model: &N) -> Result<Self> {
        Ok(self
            .performed_on(ModelRef::of(model))
            .subject_attributes(serialized(model)?))
    }
    pub fn caused_by(mut self, causer: ModelRef) -> Self {
        self.activity.causer = Some(causer);
        self.causer_explicit = true;
        self.causer_attributes.clear();
        self
    }
    pub fn by(self, causer: ModelRef) -> Self {
        self.caused_by(causer)
    }
    pub fn caused_by_model<N: Model + Serialize>(self, model: &N) -> Result<Self> {
        Ok(self
            .caused_by(ModelRef::of(model))
            .causer_attributes(serialized(model)?))
    }
    pub fn caused_by_anonymous(mut self) -> Self {
        self.activity.causer = None;
        self.causer_explicit = true;
        self.causer_attributes.clear();
        self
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
    pub fn created_at(mut self, time: Timestamp) -> Self {
        self.activity.created_at = time;
        self
    }
    pub fn use_log(mut self, name: Option<String>) -> Self {
        self.activity.log_name = name;
        self
    }
    pub fn in_log(self, name: impl Into<String>) -> Self {
        self.use_log(Some(name.into()))
    }
    pub fn subject_attributes(mut self, attributes: Attributes) -> Self {
        self.subject_attributes = attributes;
        self
    }
    pub fn causer_attributes(mut self, attributes: Attributes) -> Self {
        self.causer_attributes = attributes;
        self
    }
    pub fn when(self, condition: bool, callback: impl FnOnce(Self) -> Self) -> Self {
        if condition { callback(self) } else { self }
    }
    pub fn tap(mut self, callback: impl FnOnce(&mut ActivityDraft) -> Result<()>) -> Result<Self> {
        self.resolve_causer();
        self.causer_explicit = true;
        callback(&mut self.activity)?;
        Ok(self)
    }

    fn resolve_causer(&mut self) {
        if !self.causer_explicit {
            self.activity.causer =
                crate::scope::causer().unwrap_or_else(|| self.logger.state().causer.clone());
        }
    }

    pub async fn log(self, description: impl AsRef<str>) -> Result<Option<i64>> {
        self.log_with_hook(description, |_| Ok(())).await
    }

    async fn log_with_hook(
        mut self,
        description: impl AsRef<str>,
        hook: impl FnOnce(&mut ActivityDraft) -> Result<()>,
    ) -> Result<Option<i64>> {
        if !self.logger.is_enabled() {
            return Ok(None);
        }
        self.resolve_causer();
        for (reference, attributes) in [
            (&self.activity.subject, &mut self.subject_attributes),
            (&self.activity.causer, &mut self.causer_attributes),
        ] {
            if let Some(reference) = reference {
                attributes.entry("id").or_insert(json!(reference.id));
                attributes.entry("type").or_insert(json!(reference.kind));
            }
        }
        if self.activity.description.is_empty() {
            self.activity.description = description.as_ref().into();
        }
        self.activity.description = resolve_description(
            &self.activity,
            &self.subject_attributes,
            &self.causer_attributes,
        );
        hook(&mut self.activity)?;
        let hooks = self.logger.state().hooks.clone();
        for hook in hooks {
            hook(&mut self.activity)?;
        }
        self.logger.save(self.activity).await
    }
}

fn serialized(model: &(impl Model + Serialize)) -> Result<Attributes> {
    serde_json::to_value(model)?
        .as_object()
        .cloned()
        .ok_or_else(|| Error::Invalid("model must serialize as an object".into()))
}

fn resolve_description(
    activity: &ActivityDraft,
    subject: &Attributes,
    causer: &Attributes,
) -> String {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN
        .get_or_init(|| Regex::new(r":[a-zA-Z0-9._-]+").expect("constant regex"))
        .replace_all(&activity.description, |captures: &regex::Captures<'_>| {
            let token = captures[0].trim_end_matches('.');
            let suffix = &captures[0][token.len()..];
            let Some((root, path)) = token[1..].split_once('.') else {
                return captures[0].to_owned();
            };
            let attributes = match root {
                "properties" => &activity.properties,
                "subject" => subject,
                "causer" => causer,
                _ => return captures[0].to_owned(),
            };
            match get_path(attributes, path) {
                Some(Value::String(v)) => format!("{v}{suffix}"),
                Some(Value::Number(v)) => format!("{v}{suffix}"),
                Some(Value::Bool(v)) => format!("{}{suffix}", if *v { "1" } else { "" }),
                _ => captures[0].to_owned(),
            }
        })
        .into_owned()
}
