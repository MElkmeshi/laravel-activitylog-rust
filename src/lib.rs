#![cfg_attr(not(doctest), doc = include_str!("../README.md"))]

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
#[doc = include_str!("../tests/doc-examples.md")]
mod guide {}
