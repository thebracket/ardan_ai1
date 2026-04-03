#![deny(missing_docs)]

//! Binary entry point for the bookstore server.

use bookstore_server::{Config, run};

/// Loads configuration from the environment and starts the Axum server.
#[tokio::main]
async fn main() -> Result<(), bookstore_server::ServerError> {
    let config = Config::from_env()?;
    run(config).await
}
