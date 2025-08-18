use crate::config::{AuthType, Config};
use crate::log_transformer::LogEntry;
use base64::prelude::*;
use reqwest::Client;
use serde_json::json;
use std::time::Duration;
use thiserror::Error;
use tracing::{error, info, warn};

#[derive(Debug, Error)]
pub enum HttpClientError {
    #[error("HTTP request failed: {0}")]
    RequestFailed(#[from] reqwest::Error),
    #[error("Serialization failed: {0}")]
    SerializationFailed(#[from] serde_json::Error),
    #[error("API returned error status: {status}")]
    ApiError { status: u16 },
}

/// HTTP client for sending logs to HTTP
pub struct HttpClient {
    client: Client,
    endpoint: String,
    auth_type: AuthType,
    auth_username: Option<String>,
    auth_credentials: Option<String>,
    auth_header_name: Option<String>,
    service_name: String,
    test_mode: bool,
}

impl HttpClient {
    /// Create a new HTTP client
    pub fn new(config: &Config) -> Result<Self, HttpClientError> {
        let client = Client::builder()
            .timeout(Duration::from_secs(config.http_timeout_seconds))
            .build()?;

        Ok(HttpClient {
            client,
            endpoint: config.http_endpoint.clone(),
            auth_type: config.auth_type.clone(),
            auth_username: config.auth_username.clone(),
            auth_credentials: config.auth_credentials.clone(),
            auth_header_name: config.auth_header_name.clone(),
            service_name: config.service_name.clone(),
            test_mode: config.test_mode,
        })
    }

    /// Send a batch of logs to HTTP
    pub async fn send_logs(&self, logs: Vec<LogEntry>) -> Result<(), HttpClientError> {
        if logs.is_empty() {
            return Ok(());
        }

        if self.test_mode {
            warn!("🧪 TEST MODE: Intercepting {} logs for HTTP", logs.len());
            info!("📡 Target endpoint: {}", self.endpoint);

            for (i, log) in logs.iter().enumerate() {
                info!(
                    "📋 LOG #{}: [{}] {} | Function: {} | Region: {} | Message: {}",
                    i + 1,
                    log.log_type,
                    log.timestamp,
                    log.function_name,
                    log.aws_region,
                    log.message.chars().take(100).collect::<String>()
                );

                if !log.message.is_empty() {
                    info!(
                        "   📄 Message content: {}",
                        log.message.chars().take(200).collect::<String>()
                    );
                }
            }

            let payload = json!({
                "logs": logs,
                "source": "aws-lambda-extension",
                "service_name": self.service_name,
                "timestamp": chrono::Utc::now()
            });

            info!("📦 Complete payload that would be sent:");
            info!(
                "{}",
                serde_json::to_string_pretty(&payload).unwrap_or_default()
            );

            tokio::time::sleep(Duration::from_millis(100)).await;

            info!(
                "✅ TEST MODE: Successfully processed {} logs (not sent to real endpoint)",
                logs.len()
            );
            return Ok(());
        }

        let payload = json!({
            "logs": logs,
            "source": "aws-lambda-extension",
            "service_name": self.service_name,
            "timestamp": chrono::Utc::now()
        });

        let mut request = self
            .client
            .post(&self.endpoint)
            .header("Content-Type", "application/json")
            .body(serde_json::to_string(&payload)?);

        request = self.add_auth_headers(request)?;

        let response = request.send().await?;

        if response.status().is_success() {
            info!("Successfully sent {} logs to HTTP", logs.len());
            Ok(())
        } else {
            let status = response.status().as_u16();
            error!("Failed to send logs to HTTP. Status: {}", status);
            Err(HttpClientError::ApiError { status })
        }
    }

    fn add_auth_headers(
        &self,
        mut request: reqwest::RequestBuilder,
    ) -> Result<reqwest::RequestBuilder, HttpClientError> {
        match self.auth_type {
            AuthType::Basic => {
                if let (Some(username), Some(password)) =
                    (&self.auth_username, &self.auth_credentials)
                {
                    let encoded = BASE64_STANDARD.encode(format!("{}:{}", username, password));
                    request = request.header("Authorization", format!("Basic {}", encoded));
                }
            }
            AuthType::Bearer => {
                if let Some(token) = &self.auth_credentials {
                    request = request.header("Authorization", format!("Bearer {}", token));
                }
            }
            AuthType::ApiKey => {
                if let (Some(header_name), Some(api_key)) =
                    (&self.auth_header_name, &self.auth_credentials)
                {
                    request = request.header(header_name, api_key);
                }
            }
            AuthType::None => {
                // No authentication
            }
        }

        Ok(request)
    }
}
