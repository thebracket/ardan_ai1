use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
};
use axum::{
    extract::{Request, State},
    http::header,
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use chrono::{Duration as ChronoDuration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use rand_core::OsRng;
use serde::{Deserialize, Serialize};
use time::Duration;
use uuid::Uuid;

use crate::{
    db,
    error::{AppError, AppResult},
    models::AdminRecord,
    state::AppState,
};

pub const ADMIN_COOKIE_NAME: &str = "bookstore_admin_token";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminClaims {
    pub sub: i64,
    pub username: String,
    pub exp: usize,
}

#[derive(Debug, Clone)]
pub struct AdminSession {
    pub admin_id: i64,
    pub username: String,
}

pub async fn require_api_key(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let authorization = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| AppError::unauthorized("missing Authorization header"))?;

    let token = authorization
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::unauthorized("expected Authorization: Bearer <key>"))?;

    let parsed = Uuid::parse_str(token)
        .map_err(|_| AppError::unauthorized("api key must be a valid UUID"))?;

    let exists = sqlx::query_scalar::<_, String>("SELECT key FROM api_keys WHERE key = ?")
        .bind(parsed.to_string())
        .fetch_optional(&state.pool)
        .await?;

    if exists.is_none() {
        return Err(AppError::unauthorized("invalid api key"));
    }

    Ok(next.run(request).await)
}

pub async fn require_admin(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let jar = CookieJar::from_headers(request.headers());
    let Some(cookie) = jar.get(ADMIN_COOKIE_NAME) else {
        return Redirect::to("/admin/login").into_response();
    };

    let claims = match decode_admin_claims(cookie.value(), &state.config.jwt_secret) {
        Ok(claims) => claims,
        Err(_) => {
            let jar = CookieJar::new().remove(clear_auth_cookie(state.config.secure_cookies));
            return (jar, Redirect::to("/admin/login")).into_response();
        }
    };

    let admin = match db::get_admin_record(&state.pool, claims.sub).await {
        Ok(Some(admin)) => admin,
        Ok(None) | Err(_) => {
            let jar = CookieJar::new().remove(clear_auth_cookie(state.config.secure_cookies));
            return (jar, Redirect::to("/admin/login")).into_response();
        }
    };

    request.extensions_mut().insert(AdminSession {
        admin_id: admin.id,
        username: admin.username,
    });

    next.run(request).await
}

pub fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|_| AppError::PasswordHash)
}

pub fn verify_password(password: &str, admin: &AdminRecord) -> AppResult<bool> {
    let parsed_hash =
        PasswordHash::new(&admin.password_hash).map_err(|_| AppError::PasswordHash)?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

pub fn issue_admin_token(admin_id: i64, username: &str, secret: &str) -> AppResult<String> {
    let expiration = Utc::now() + ChronoDuration::hours(8);
    let claims = AdminClaims {
        sub: admin_id,
        username: username.to_string(),
        exp: expiration.timestamp() as usize,
    };
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(Into::into)
}

pub fn build_auth_cookie(token: &str, secure: bool) -> Cookie<'static> {
    Cookie::build((ADMIN_COOKIE_NAME, token.to_string()))
        .http_only(true)
        .path("/")
        .same_site(SameSite::Lax)
        .secure(secure)
        .max_age(Duration::hours(8))
        .build()
}

pub fn clear_auth_cookie(secure: bool) -> Cookie<'static> {
    Cookie::build((ADMIN_COOKIE_NAME, String::new()))
        .http_only(true)
        .path("/")
        .same_site(SameSite::Lax)
        .secure(secure)
        .max_age(Duration::seconds(0))
        .build()
}

fn decode_admin_claims(token: &str, secret: &str) -> AppResult<AdminClaims> {
    let validation = Validation::new(Algorithm::HS256);
    decode::<AdminClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map(|token_data| token_data.claims)
    .map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::AdminRecord;

    #[test]
    fn seeded_admin_hash_verifies_test_password() {
        let admin = AdminRecord {
            id: 1,
            username: "test".to_string(),
            password_hash:
                "$argon2id$v=19$m=19456,t=2,p=1$Ym9va3N0b3JlLXNlZWQtMDE$OYdc9cHWs2uGYUamgIZ46Empp9GxRah8zid4rmzSiPs"
                    .to_string(),
        };

        assert!(verify_password("test", &admin).unwrap());
    }
}
