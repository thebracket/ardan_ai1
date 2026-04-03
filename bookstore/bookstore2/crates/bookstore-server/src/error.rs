//! Error types emitted by the server bootstrap layer.

use std::{net::AddrParseError, num::ParseIntError, str::ParseBoolError};

use thiserror::Error;

use bookstore_infra_sqlite::SqliteInfrastructureError;

/// Represents failures that prevent the server from starting or running.
#[derive(Debug, Error)]
pub enum ServerError {
    /// A required environment variable was not present.
    #[error("missing required environment variable `{0}`")]
    MissingEnv(&'static str),
    /// An integer environment variable could not be parsed.
    #[error("failed to parse environment variable `{name}` with value `{value}`")]
    ParseEnv {
        /// The variable name that failed to parse.
        name: &'static str,
        /// The original string value.
        value: String,
        /// The parse failure.
        source: ParseIntError,
    },
    /// A boolean environment variable could not be parsed.
    #[error("failed to parse environment variable `{name}` with value `{value}`")]
    ParseBoolEnv {
        /// The variable name that failed to parse.
        name: &'static str,
        /// The original string value.
        value: String,
        /// The parse failure.
        source: ParseBoolError,
    },
    /// The SQLite connection URL could not be parsed.
    #[error("the SQLite connection string is invalid")]
    DatabaseUrl(#[source] sqlx::Error),
    /// The database directory could not be created.
    #[error("failed to create the SQLite data directory")]
    CreateDataDir(#[source] std::io::Error),
    /// The database layer failed to initialize.
    #[error(transparent)]
    Infrastructure(#[from] SqliteInfrastructureError),
    /// SQLx migrations could not be applied.
    #[error("failed to apply database migrations")]
    Migrate(#[source] sqlx::migrate::MigrateError),
    /// The configured bind address was invalid.
    #[error("the bind address is invalid")]
    BindAddress(#[source] AddrParseError),
    /// The TCP listener could not bind the configured address.
    #[error("failed to bind the listening socket")]
    Bind(#[source] std::io::Error),
    /// The Axum server exited with an error.
    #[error("the HTTP server exited unexpectedly")]
    Serve(#[source] std::io::Error),
    /// OpenTelemetry could not be initialized.
    #[error("failed to initialize OpenTelemetry")]
    Telemetry(String),
}
