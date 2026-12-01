use serde::{Deserialize, Serialize};

/// Explicit-flush buffering, disabled by default.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BufferConfig {
    /// Queue activities until the owning logger is flushed.
    pub enabled: bool,
}

/// Database options use the application's real connection names.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Enable logging by default.
    pub enabled: bool,
    /// Retention in 24-hour days for the cleanup command; defaults to 365.
    pub clean_after_days: u32,
    /// Log assigned to new activities; defaults to `Some("default")`.
    pub default_log_name: Option<String>,
    /// Columns excluded from every automatic model snapshot.
    pub default_except_attributes: Vec<String>,
    /// Destination table; defaults to `activity_log`.
    pub table_name: String,
    /// Named database connection, or the application's default connection.
    pub database_connection: Option<String>,
    /// Buffering settings for explicitly owned loggers.
    pub buffer: BufferConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            clean_after_days: 365,
            default_log_name: Some("default".into()),
            default_except_attributes: Vec::new(),
            table_name: "activity_log".into(),
            database_connection: None,
            buffer: BufferConfig::default(),
        }
    }
}
