#![deny(missing_docs)]

//! SQLite infrastructure adapters for the bookstore service.

mod error;
mod password;
mod sqlite_repository;

pub use error::SqliteInfrastructureError;
pub use password::ArgonPasswordManager;
pub use sqlite_repository::SqliteRepository;
