//! Web-layer error mapping for JSON API handlers.

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use bookstore_application::ApplicationError;
use serde::Serialize;

/// Represents a JSON API error response.
#[derive(Debug)]
pub(crate) struct WebError(pub(crate) ApplicationError);

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for WebError {
    fn into_response(self) -> Response {
        let status = match self.0 {
            ApplicationError::Validation(_) => StatusCode::BAD_REQUEST,
            ApplicationError::Unauthorized | ApplicationError::AuthenticationFailed => {
                StatusCode::UNAUTHORIZED
            }
            ApplicationError::Forbidden(_) => StatusCode::FORBIDDEN,
            ApplicationError::NotFound(_) => StatusCode::NOT_FOUND,
            ApplicationError::Conflict(_) => StatusCode::CONFLICT,
            ApplicationError::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
        };
        let body = Json(ErrorBody {
            error: self.0.to_string(),
        });
        (status, body).into_response()
    }
}

impl From<ApplicationError> for WebError {
    fn from(value: ApplicationError) -> Self {
        Self(value)
    }
}
