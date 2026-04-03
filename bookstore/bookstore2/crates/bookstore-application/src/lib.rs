#![deny(missing_docs)]

//! Application services for the bookstore service.

mod error;
mod service;

pub use error::ApplicationError;
pub use service::BookstoreService;
