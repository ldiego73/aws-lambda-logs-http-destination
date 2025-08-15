use lambda_extension::{service_fn, tracing, Error, Extension, SharedService};

mod config;
mod http_client;
mod log_transformer;
mod logs_extension;

use logs_extension::logs_processor;

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();
    tracing::info!("Starting AWS Lambda Logs HTTP Destination Extension");

    Extension::new()
        .with_logs_processor(SharedService::new(service_fn(logs_processor)))
        .run()
        .await
}
