use crate::config::LambdaMetadata;
use chrono::{DateTime, Utc};
use lambda_extension::{LambdaLog, LambdaLogRecord};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: DateTime<Utc>,
    pub level: String,
    pub message: String,
    pub source: String,
    // Lambda function metadata - owned strings
    pub function_name: String,
    pub function_version: String,
    pub function_memory_size: String,
    pub aws_region: String,
    pub architecture: String,
    pub log_type: String,
}

const DEFAULT_LEVEL: &str = "INFO";
const SOURCE_FUNCTION: &str = "lambda_function";
const SOURCE_EXTENSION: &str = "lambda_extension";
const TYPE_FUNCTION: &str = "function";
const TYPE_EXTENSION: &str = "extension";

/// Transforms Lambda logs into log format
pub struct LogTransformer {
    metadata: LambdaMetadata,
}

impl LogTransformer {
    pub fn new(metadata: LambdaMetadata) -> Self {
        Self { metadata }
    }

    /// Transform a batch of Lambda logs into log format, filtering out unknown types
    pub fn transform_logs(&self, logs: Vec<LambdaLog>) -> Vec<LogEntry> {
        logs.into_iter()
            .filter_map(|log| self.transform_single_log_filtered(log))
            .collect()
    }

    fn transform_single_log_filtered(&self, log: LambdaLog) -> Option<LogEntry> {
        let timestamp = log.time;

        let (message, source, log_type) = match log.record {
            LambdaLogRecord::Function(record) => {
                (record.to_string(), SOURCE_FUNCTION, TYPE_FUNCTION)
            }
            LambdaLogRecord::Extension(record) => {
                (record.to_string(), SOURCE_EXTENSION, TYPE_EXTENSION)
            }
            _ => {
                tracing::debug!("Skipping unknown log type");
                return None;
            }
        };

        Some(LogEntry {
            timestamp,
            level: DEFAULT_LEVEL.to_string(),
            message,
            source: source.to_string(),
            function_name: self.metadata.function_name.clone(),
            function_version: self.metadata.function_version.clone(),
            function_memory_size: self.metadata.function_memory_size.clone(),
            aws_region: self.metadata.aws_region.clone(),
            architecture: self.metadata.architecture.to_string(),
            log_type: log_type.to_string(),
        })
    }
}
