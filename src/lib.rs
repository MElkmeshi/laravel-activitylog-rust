#![doc = include_str!("../README.md")]

mod activity;
mod logger;
mod model;
mod provider;

pub use activity::{Activity, ActivityMigration, ActivityQuery, SubjectResolver};
pub use logger::{
    ActivityLog, BeforeLogging, BufferConfig, Causer, CauserResolver, CleanActivityLogAction,
    Config, DefaultCleanAction, DefaultLogAction, LogActivityAction, PendingActivityLog,
};
pub use model::{
    ActivityModel, ActivitySink, EventDescription, LogOptions, LoggedModels, ModelSnapshot,
};
pub use provider::{ActivitylogServiceProvider, CleanActivitylogCommand, DatabaseFactory};
pub use spatie_laravel_contracts::{
    Error, Result,
    database::{Attributes, Database, Key, Model, ModelRef},
};

#[cfg(doctest)]
mod guide {
    #[doc = include_str!("../docs/introduction.md")]
    mod introduction {}
    #[doc = include_str!("../docs/installation-and-setup.md")]
    mod installation {}
    #[doc = include_str!("../docs/basic-usage/logging-activity.md")]
    mod logging {}
    #[doc = include_str!("../docs/basic-usage/cleaning-up-the-log.md")]
    mod cleaning {}
    #[doc = include_str!("../docs/advanced-usage/logging-model-events.md")]
    mod models {}
    #[doc = include_str!("../docs/advanced-usage/log-options.md")]
    mod options {}
    #[doc = include_str!("../docs/advanced-usage/using-placeholders.md")]
    mod placeholders {}
    #[doc = include_str!("../docs/advanced-usage/define-causer-for-runtime.md")]
    mod runtime_causer {}
    #[doc = include_str!("../docs/advanced-usage/causer-resolver.md")]
    mod resolver {}
    #[doc = include_str!("../docs/advanced-usage/using-multiple-logs.md")]
    mod logs {}
    #[doc = include_str!("../docs/advanced-usage/disabling-logging.md")]
    mod disabling {}
    #[doc = include_str!("../docs/advanced-usage/before-logging-hook.md")]
    mod hooks {}
    #[doc = include_str!("../docs/advanced-usage/customizing-actions.md")]
    mod actions {}
    #[doc = include_str!("../docs/advanced-usage/buffering.md")]
    mod buffering {}
}
