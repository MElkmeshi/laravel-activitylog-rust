use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BufferConfig {
    pub enabled: bool,
}

/// Database options use the application's real connection names.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub enabled: bool,
    pub clean_after_days: u32,
    pub default_log_name: Option<String>,
    pub default_except_attributes: Vec<String>,
    pub table_name: String,
    pub database_connection: Option<String>,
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
