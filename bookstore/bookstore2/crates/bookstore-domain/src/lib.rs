#![deny(missing_docs)]

//! Domain models, validation, and ports for the bookstore service.

pub mod error;
pub mod models;
pub mod ports;

pub use error::{PortError, ValidationError};
pub use models::{
    AdminAccount, AdminLogin, AdminPasswordChange, AdminUser, Author, BookAuthorLink, BookDetails,
    BookSummary, BookTagLink, CreateAdmin, CreateAuthor, CreateBook, StoredAdminUpdate, Tag,
    UpdateAdmin, UpdateAuthor, UpdateBook, normalize_tag,
};
pub use ports::{CatalogRepository, PasswordManager};
