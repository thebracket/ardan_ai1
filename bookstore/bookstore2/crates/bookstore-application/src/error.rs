//! Error types emitted by the application layer.

use bookstore_domain::{PortError, ValidationError};
use thiserror::Error;

/// Represents failures returned by application use cases.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ApplicationError {
    /// Input validation failed before any state change was attempted.
    #[error(transparent)]
    Validation(#[from] ValidationError),
    /// The caller is not authorized to perform the request.
    #[error("the caller is not authorized")]
    Unauthorized,
    /// The supplied admin credentials were invalid.
    #[error("invalid credentials")]
    AuthenticationFailed,
    /// The caller is authenticated but forbidden from performing the action.
    #[error("{0}")]
    Forbidden(&'static str),
    /// The requested resource does not exist.
    #[error("{0} was not found")]
    NotFound(&'static str),
    /// The requested state conflicts with existing data.
    #[error("{0} already exists")]
    Conflict(&'static str),
    /// A backing dependency could not complete the request.
    #[error("a required dependency is unavailable")]
    Unavailable,
}

impl From<PortError> for ApplicationError {
    /// Converts a port error into an application error without adding logging.
    fn from(value: PortError) -> Self {
        match value {
            PortError::NotFound(entity) => Self::NotFound(entity),
            PortError::Conflict(entity) => Self::Conflict(entity),
            PortError::Unavailable | PortError::Internal | PortError::InvalidState(_) => {
                Self::Unavailable
            }
        }
    }
}
