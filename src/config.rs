use serde::Deserialize;
use std::borrow::Cow;
use std::env;

#[derive(Debug, Clone, Deserialize)]
pub enum AuthType {
    #[serde(rename = "basic")]
    Basic,
    #[serde(rename = "bearer")]
    Bearer,
    #[serde(rename = "apikey")]
    ApiKey,
    #[serde(rename = "none")]
    None,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub http_endpoint: String,
    pub http_timeout_seconds: u64,
    pub auth_type: AuthType,
    pub auth_username: Option<String>,
    pub auth_credentials: Option<String>,
    pub auth_header_name: Option<String>,
    pub service_name: String,
    pub test_mode: bool,
}

#[derive(Debug, Clone)]
pub struct LambdaMetadata {
    pub function_name: String,
    pub function_version: String,
    pub function_memory_size: String,
    pub aws_region: String,
    pub architecture: Cow<'static, str>,
}

const DEFAULT_TIMEOUT: u64 = 30;
const DEFAULT_TEST_MODE: bool = false;

macro_rules! get_env_var {
    ($var:expr) => {
        env::var($var).map_err(|_| ConfigError::MissingEnvVar($var))?
    };
}

impl LambdaMetadata {
    pub fn from_env() -> Result<Self, ConfigError> {
        Ok(LambdaMetadata {
            function_name: get_env_var!("AWS_LAMBDA_FUNCTION_NAME"),
            function_version: get_env_var!("AWS_LAMBDA_FUNCTION_VERSION"),
            function_memory_size: get_env_var!("AWS_LAMBDA_FUNCTION_MEMORY_SIZE"),
            aws_region: get_env_var!("AWS_REGION"),
            architecture: Self::detect_architecture(),
        })
    }

    /// Detect the Lambda function architecture
    fn detect_architecture() -> Cow<'static, str> {
        match std::env::consts::ARCH {
            "x86_64" => Cow::Borrowed("x86_64"),
            "aarch64" => Cow::Borrowed("arm64"),
            arch => Cow::Borrowed(arch),
        }
    }
}

impl Config {
    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self, ConfigError> {
        let http_endpoint = env::var("LAMBDA_LOG_HTTP_ENDPOINT")
            .map_err(|_| ConfigError::MissingEnvVar("lambda_log_http_endpoint"))?;

        let http_timeout_seconds = env::var("LAMBDA_LOG_TIMEOUT_SECONDS")
            .map(|s| s.parse().unwrap_or(DEFAULT_TIMEOUT))
            .unwrap_or(DEFAULT_TIMEOUT);

        let auth_type = env::var("LAMBDA_LOG_AUTH_TYPE")
            .unwrap_or_else(|_| "none".to_string())
            .to_lowercase();

        let auth_type = match auth_type.as_str() {
            "basic" => AuthType::Basic,
            "bearer" => AuthType::Bearer,
            "apikey" => AuthType::ApiKey,
            _ => AuthType::None,
        };

        let service_name = env::var("LAMBDA_LOG_SERVICE_NAME")
            .map_err(|_| ConfigError::MissingEnvVar("lambda_log_service_name"))?;

        let auth_username = env::var("LAMBDA_LOG_AUTH_USERNAME").ok();
        let auth_credentials = env::var("LAMBDA_LOG_AUTH_CREDENTIALS").ok();
        let auth_header_name = env::var("LAMBDA_LOG_AUTH_HEADER_NAME").ok();

        let test_mode = env::var("LAMBDA_LOG_TEST_MODE")
            .map(|s| s.parse().unwrap_or(DEFAULT_TEST_MODE))
            .unwrap_or(DEFAULT_TEST_MODE);

        Ok(Config {
            http_endpoint,
            http_timeout_seconds,
            auth_type,
            auth_username,
            auth_credentials,
            auth_header_name,
            service_name,
            test_mode,
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Missing environment variable: {0}")]
    MissingEnvVar(&'static str),
}
