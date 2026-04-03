//! Error types emitted by the domain layer.

use thiserror::Error;

/// Represents invalid user or API input detected by domain validation.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ValidationError {
    /// The input is missing a required field.
    #[error("`{0}` is required")]
    MissingField(&'static str),
    /// The input contains an invalid identifier.
    #[error("`{0}` must be greater than zero")]
    InvalidId(&'static str),
    /// The supplied tag does not meet the lowercase single-word rules.
    #[error("`tag` must be a lowercase single word using letters, digits, or hyphens")]
    InvalidTag,
    /// The supplied password is too short.
    #[error("`password` must be at least 4 characters long")]
    PasswordTooShort,
}

/// Represents failures raised while talking to a domain port.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PortError {
    /// The requested record was not found.
    #[error("{0} was not found")]
    NotFound(&'static str),
    /// The requested change conflicts with existing state.
    #[error("{0} already exists")]
    Conflict(&'static str),
    /// The port is temporarily unavailable.
    #[error("the backing service is unavailable")]
    Unavailable,
    /// The port rejected the requested state transition.
    #[error("{0} is invalid")]
    InvalidState(&'static str),
    /// The port encountered an internal error.
    #[error("an internal port error occurred")]
    Internal,
}
