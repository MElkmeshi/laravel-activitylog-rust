use crate::{ActivityDraft, Attributes, LogOptions, Model, ModelRef, Result};
use serde_json::{Value, json};

/// Explicit snapshots allow applications to supply redacted, related or formatted values.
#[derive(Debug, Clone)]
pub struct ModelSnapshot {
    /// Identity of the model represented by the snapshot.
    pub reference: ModelRef,
    /// Formatted values used by default for logged changes and placeholders.
    pub attributes: Attributes,
    /// Stored values used to detect changes and satisfy raw-value selections.
    pub raw_attributes: Attributes,
}

/// Opt a native framework model into activity logging.
pub trait ActivityModel: Model {
    /// Select safe columns and configure model-event logging.
    fn get_activitylog_options(&self) -> LogOptions {
        LogOptions::defaults()
    }

    /// Event names to record; defaults to created, updated and deleted.
    fn events_to_be_recorded(&self) -> Vec<String> {
        ["created", "updated", "deleted"].map(str::to_owned).into()
    }

    /// Whether this particular model should be logged.
    fn activity_logging_enabled(&self) -> bool {
        true
    }

    /// Uses database column names, including fields hidden by Serde. Select safe columns explicitly.
    /// Override this method for related/accessor data; there is no runtime model registry.
    ///
    /// # Errors
    /// Returns an error if a column cannot be represented as JSON.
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
    ///
    /// # Errors
    /// Returns an error if the current snapshot or an old column cannot be represented as JSON.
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

    /// Edit the draft after placeholder substitution and before logger hooks.
    ///
    /// # Errors
    /// Return an error to prevent persistence and fail the model event listener.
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
        _ => return Err(crate::Error::UnsupportedColumnValue),
    })
}
