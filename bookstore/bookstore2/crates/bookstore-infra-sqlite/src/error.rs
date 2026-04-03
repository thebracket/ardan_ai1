//! Error types emitted by the SQLite infrastructure layer.

use thiserror::Error;

/// Represents top-level infrastructure failures such as connection or migration setup.
#[derive(Debug, Error)]
pub enum SqliteInfrastructureError {
    /// The database pool could not be created.
    #[error("failed to connect to the SQLite database")]
    Connect(#[source] sqlx::Error),
}
