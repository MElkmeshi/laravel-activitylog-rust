#![doc = include_str!("../README.md")]

mod activity;
mod cleanup;
mod config;
mod logger;
mod model;
mod provider;
mod scope;

pub use scope::{with_causer, without_logging};

pub use activity::{Activity, ActivityDraft, ActivityQuery, ModelRef, migrations};
pub use cleanup::CleanActivityLog;
pub use config::{BufferConfig, Config};
pub use laravel::model::Model;
pub use logger::{
    ActivityLog, ActivityRecord, BeforeLogging, ModelActivityLog, PendingActivityLog,
};
pub use model::{ActivityModel, LogOptions, ModelSnapshot};
pub use provider::{observe, observe_with_model, service_provider, service_provider_with_model};

/// JSON attributes selected for an activity.
pub type Attributes = serde_json::Map<String, serde_json::Value>;
/// The result of an activity logging operation.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors preserve database failures and invalid package input separately.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Framework(laravel::Error),
    #[error(transparent)]
    Serialization(#[from] serde_json::Error),
    #[error("{0}")]
    Invalid(String),
}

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
mod guide {}
