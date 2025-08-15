// logs_extension.rs
use crate::config::{Config, LambdaMetadata};
use crate::http_client::HttpClient;
use crate::log_transformer::LogTransformer;
use lambda_extension::{tracing, Error, LambdaLog};
use once_cell::sync::OnceCell;
use std::sync::Arc;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ProcessorError {
    #[error("Configuration error: {0}")]
    Config(#[from] crate::config::ConfigError),
    #[error("HTTP client error: {0}")]
    HttpClient(String),
    #[error("Initialization error: {0}")]
    Initialization(String),
}

pub struct LogsProcessor {
    http_client: Arc<HttpClient>,
    transformer: LogTransformer,
}

static PROCESSOR: OnceCell<LogsProcessor> = OnceCell::new();

impl LogsProcessor {
    fn new(config: Config, metadata: LambdaMetadata) -> Result<Self, ProcessorError> {
        tracing::info!(
            "Lambda Extension initialized - Function: {}, Version: {}, Architecture: {}, Region: {}, Memory: {}MB",
            metadata.function_name,
            metadata.function_version,
            metadata.architecture,
            metadata.aws_region,
            metadata.function_memory_size
        );

        let http_client = Arc::new(
            HttpClient::new(&config).map_err(|e| ProcessorError::Initialization(e.to_string()))?,
        );

        let transformer = LogTransformer::new(metadata);

        Ok(LogsProcessor {
            http_client,
            transformer,
        })
    }

    pub fn instance() -> Result<&'static LogsProcessor, ProcessorError> {
        PROCESSOR.get_or_try_init(|| {
            let config = Config::from_env()?;
            let metadata = LambdaMetadata::from_env()?;
            Self::new(config, metadata)
        })
    }

    pub async fn process_logs(&self, logs: Vec<LambdaLog>) -> Result<(), ProcessorError> {
        if logs.is_empty() {
            tracing::debug!("No logs to process");
            return Ok(());
        }

        tracing::debug!("Processing {} logs", logs.len());

        let logs = self.transformer.transform_logs(logs);

        if logs.is_empty() {
            tracing::debug!("No valid logs after transformation");
            return Ok(());
        }

        self.http_client
            .send_logs(logs)
            .await
            .map_err(|e| ProcessorError::HttpClient(e.to_string()))?;

        Ok(())
    }
}

pub async fn logs_processor(logs: Vec<LambdaLog>) -> Result<(), Error> {
    let processor = LogsProcessor::instance().map_err(|e| Error::from(e.to_string()))?;

    processor
        .process_logs(logs)
        .await
        .map_err(|e| Error::from(e.to_string()))?;

    Ok(())
}
