//! Password hashing infrastructure backed by Argon2.

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
};
use bookstore_domain::{PasswordManager, PortError};
use rand::rngs::OsRng;
use tracing::error;

/// Hashes and verifies passwords using Argon2id.
#[derive(Clone, Debug, Default)]
pub struct ArgonPasswordManager;

impl PasswordManager for ArgonPasswordManager {
    /// Hashes a password for storage.
    ///
    /// Returns `PortError::Internal` when hashing fails.
    fn hash_password(&self, password: &str) -> Result<String, PortError> {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|error| {
                error!(?error, "failed to hash password");
                PortError::Internal
            })
    }

    /// Verifies a password against a stored hash.
    ///
    /// Returns `Ok(false)` when the password does not match.
    fn verify_password(&self, password: &str, password_hash: &str) -> Result<bool, PortError> {
        let parsed_hash = match PasswordHash::new(password_hash) {
            Ok(parsed_hash) => parsed_hash,
            Err(error) => {
                error!(?error, "stored password hash could not be parsed");
                return Err(PortError::Internal);
            }
        };
        match Argon2::default().verify_password(password.as_bytes(), &parsed_hash) {
            Ok(()) => Ok(true),
            Err(argon2::password_hash::Error::Password) => Ok(false),
            Err(error) => {
                error!(?error, "failed to verify password");
                Err(PortError::Internal)
            }
        }
    }
}
