use askama::Error as TemplateError;
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{message}")]
    Http { status: StatusCode, message: String },
    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),
    #[error(transparent)]
    Migrate(#[from] sqlx::migrate::MigrateError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Jwt(#[from] jsonwebtoken::errors::Error),
    #[error(transparent)]
    Template(#[from] TemplateError),
    #[error("password hashing error")]
    PasswordHash,
}

impl AppError {
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::Http {
            status: StatusCode::BAD_REQUEST,
            message: message.into(),
        }
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::Http {
            status: StatusCode::UNAUTHORIZED,
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::Http {
            status: StatusCode::NOT_FOUND,
            message: message.into(),
        }
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::Http {
            status: StatusCode::CONFLICT,
            message: message.into(),
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Http {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: message.into(),
        }
    }

    pub fn into_status_and_message(self) -> (StatusCode, String) {
        match self {
            Self::Http { status, message } => (status, message),
            Self::Sqlx(error) => {
                tracing::error!("database error: {error}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "database operation failed".to_string(),
                )
            }
            Self::Io(error) => {
                tracing::error!("io error: {error}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "io operation failed".to_string(),
                )
            }
            Self::Migrate(error) => {
                tracing::error!("migration error: {error}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "database migration failed".to_string(),
                )
            }
            Self::Jwt(error) => {
                tracing::warn!("jwt error: {error}");
                (
                    StatusCode::UNAUTHORIZED,
                    "invalid or expired authentication token".to_string(),
                )
            }
            Self::Template(error) => {
                tracing::error!("template error: {error}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "failed to render page".to_string(),
                )
            }
            Self::PasswordHash => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "password hashing failed".to_string(),
            ),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = self.into_status_and_message();
        (status, axum::Json(json!({ "error": message }))).into_response()
    }
}
