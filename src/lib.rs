#![doc = include_str!("../README.md")]

mod activity;
mod logger;
mod model;
mod provider;

pub use activity::{Activity, ActivityDraft, ActivityQuery, ModelRef, migrations};
pub use laravel::model::Model;
pub use logger::{ActivityLog, BeforeLogging, BufferConfig, Config, PendingActivityLog};
pub use model::{ActivityModel, LogOptions, ModelSnapshot};
pub use provider::{ActivitylogServiceProvider, clean_activitylog};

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
