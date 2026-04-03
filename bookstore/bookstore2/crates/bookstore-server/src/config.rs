//! Environment-driven configuration for the bookstore server.

use std::env;

use bookstore_web::WebConfig;

use crate::ServerError;

/// Stores all configuration required to run the bookstore server.
#[derive(Debug, Clone)]
pub struct Config {
    /// The socket address that Axum should bind to.
    pub bind_address: String,
    /// The SQLite connection string understood by SQLx.
    pub database_url: String,
    /// The maximum number of SQLite pool connections.
    pub database_max_connections: u32,
    /// The secret used to sign admin JWT cookies.
    pub jwt_secret: String,
    /// The cookie name used for the admin session cookie.
    pub admin_cookie_name: String,
    /// The session lifetime, in seconds.
    pub jwt_ttl_seconds: u64,
    /// Whether admin cookies should be marked `Secure`.
    pub secure_cookies: bool,
    /// The optional OTLP endpoint used for OpenTelemetry export.
    pub otel_exporter_otlp_endpoint: Option<String>,
    /// The service name reported to OpenTelemetry exporters.
    pub otel_service_name: String,
}

impl Config {
    /// Loads configuration from environment variables after reading a `.env` file when present.
    ///
    /// Returns an error when required configuration is missing or malformed.
    pub fn from_env() -> Result<Self, ServerError> {
        let _ = dotenvy::dotenv();
        Ok(Self {
            bind_address: env::var("BOOKSTORE_BIND_ADDR")
                .unwrap_or_else(|_| "0.0.0.0:3000".to_owned()),
            database_url: env::var("BOOKSTORE_DATABASE_URL")
                .unwrap_or_else(|_| "sqlite://data/bookstore.db".to_owned()),
            database_max_connections: parse_u32(
                "BOOKSTORE_DATABASE_MAX_CONNECTIONS",
                env::var("BOOKSTORE_DATABASE_MAX_CONNECTIONS")
                    .unwrap_or_else(|_| "5".to_owned()),
            )?,
            jwt_secret: env::var("BOOKSTORE_JWT_SECRET")
                .map_err(|_| ServerError::MissingEnv("BOOKSTORE_JWT_SECRET"))?,
            admin_cookie_name: env::var("BOOKSTORE_ADMIN_COOKIE_NAME")
                .unwrap_or_else(|_| "bookstore_admin".to_owned()),
            jwt_ttl_seconds: parse_u64(
                "BOOKSTORE_JWT_TTL_SECONDS",
                env::var("BOOKSTORE_JWT_TTL_SECONDS")
                    .unwrap_or_else(|_| "86400".to_owned()),
            )?,
            secure_cookies: parse_bool(
                "BOOKSTORE_SECURE_COOKIES",
                env::var("BOOKSTORE_SECURE_COOKIES")
                    .unwrap_or_else(|_| "false".to_owned()),
            )?,
            otel_exporter_otlp_endpoint: env::var("OTEL_EXPORTER_OTLP_ENDPOINT").ok(),
            otel_service_name: env::var("OTEL_SERVICE_NAME")
                .unwrap_or_else(|_| "bookstore-server".to_owned()),
        })
    }

    /// Converts the server configuration into the web-layer subset used by the router.
    ///
    /// The function is pure.
    pub fn web_config(&self) -> WebConfig {
        WebConfig {
            jwt_secret: self.jwt_secret.clone(),
            admin_cookie_name: self.admin_cookie_name.clone(),
            jwt_ttl_seconds: self.jwt_ttl_seconds,
            secure_cookies: self.secure_cookies,
        }
    }
}

fn parse_u32(name: &'static str, value: String) -> Result<u32, ServerError> {
    value.parse::<u32>().map_err(|source| ServerError::ParseEnv {
        name,
        value,
        source,
    })
}

fn parse_u64(name: &'static str, value: String) -> Result<u64, ServerError> {
    value.parse::<u64>().map_err(|source| ServerError::ParseEnv {
        name,
        value,
        source,
    })
}

fn parse_bool(name: &'static str, value: String) -> Result<bool, ServerError> {
    value.parse::<bool>().map_err(|source| ServerError::ParseBoolEnv {
        name,
        value,
        source,
    })
}
