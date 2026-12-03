#![doc = include_str!("../README.md")]
#![deny(missing_docs, missing_debug_implementations)]

mod activity;
mod cleanup;
mod config;
mod log_options;
mod logger;
mod model;
mod provider;
mod scope;

pub use scope::{with_causer, without_logging};

pub use activity::{Activity, ActivityDraft, ActivityQuery, ModelKey, ModelRef, migrations};
pub use cleanup::CleanActivityLog;
pub use config::{BufferConfig, Config};
pub use laravel::model::Model;
pub use log_options::LogOptions;
pub use logger::{ActivityLog, ActivityRecord, ModelActivityLog, PendingActivityLog};
pub use model::{ActivityModel, ModelSnapshot};
pub use provider::{observe, observe_with_model, service_provider, service_provider_with_model};

/// JSON attributes selected for an activity.
pub type Attributes = serde_json::Map<String, serde_json::Value>;
/// The result of an activity logging operation.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors preserve database failures and invalid package input separately.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A native framework or database operation failed.
    #[error("{0}")]
    Framework(laravel::Error),
    /// Model attributes could not be serialized.
    #[error(transparent)]
    Serialization(#[from] serde_json::Error),
    /// Cleanup requires at least one day of retention.
    #[error("days must be a positive integer")]
    InvalidRetention,
    /// The retention period exceeds the representable date range.
    #[error("retention period exceeds the supported date range")]
    RetentionOutOfRange,
    /// Custom columns must not replace a built-in activity field.
    #[error("custom column conflicts with activity field: {0}")]
    ReservedColumn(String),
    /// Model serialization must produce a JSON object for placeholders.
    #[error("model must serialize as an object")]
    InvalidModelAttributes,
    /// A database value needs a custom snapshot implementation.
    #[error("unsupported model column value; override activity_snapshot")]
    UnsupportedColumnValue,
    /// Provider-managed observers cannot own an explicit-flush buffer.
    #[error(
        "automatic observers require immediate logging; use an explicitly owned ActivityLog for buffering and call flush().await"
    )]
    BufferedObservers,
}

// Laravel's error accepts arbitrary errors and deliberately does not implement std::error::Error.
impl From<laravel::Error> for Error {
    fn from(error: laravel::Error) -> Self {
        Self::Framework(error)
    }
}

#[cfg(doctest)]
#[doc = include_str!("../docs/installation-and-setup.md")]
#[doc = include_str!("../docs/basic-usage/logging-activity.md")]
#[doc = include_str!("../docs/basic-usage/cleaning-up-the-log.md")]
#[doc = include_str!("../docs/advanced-usage/logging-model-events.md")]
#[doc = include_str!("../docs/advanced-usage/log-options.md")]
#[doc = include_str!("../docs/advanced-usage/buffering.md")]
#[doc = include_str!("../docs/advanced-usage/before-logging-hook.md")]
mod guide {}
