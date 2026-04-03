use std::{env, net::SocketAddr};

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: SocketAddr,
    pub database_url: String,
    pub jwt_secret: String,
    pub secure_cookies: bool,
}

impl Config {
    pub fn from_env() -> AppResult<Self> {
        let bind_addr = env::var("BIND_ADDRESS")
            .unwrap_or_else(|_| "0.0.0.0:3000".to_string())
            .parse()
            .map_err(|error| AppError::internal(format!("invalid BIND_ADDRESS: {error}")))?;

        let database_url =
            env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://bookstore.db".to_string());

        let environment = env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());
        let jwt_secret = match env::var("JWT_SECRET") {
            Ok(value) if !value.trim().is_empty() => value,
            Ok(_) => {
                return Err(AppError::internal(
                    "JWT_SECRET must not be empty when set".to_string(),
                ));
            }
            Err(_) if environment.eq_ignore_ascii_case("production") => {
                return Err(AppError::internal(
                    "JWT_SECRET must be set in production".to_string(),
                ));
            }
            Err(_) => "dev_jwt_secret".to_string(),
        };

        let secure_cookies = env::var("SECURE_COOKIES")
            .map(|value| matches!(value.as_str(), "1" | "true" | "TRUE" | "yes" | "YES"))
            .unwrap_or_else(|_| environment.eq_ignore_ascii_case("production"));

        Ok(Self {
            bind_addr,
            database_url,
            jwt_secret,
            secure_cookies,
        })
    }
}
