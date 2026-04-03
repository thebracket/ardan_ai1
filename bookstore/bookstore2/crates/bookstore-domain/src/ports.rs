//! Domain ports implemented by infrastructure adapters.

use async_trait::async_trait;
use uuid::Uuid;

use crate::{
    AdminAccount, AdminUser, Author, BookAuthorLink, BookDetails, BookSummary, BookTagLink,
    CreateAuthor, CreateBook, PortError, StoredAdminUpdate, Tag, UpdateAuthor, UpdateBook,
};

/// Provides catalog and admin persistence capabilities to the application layer.
#[async_trait]
pub trait CatalogRepository: Clone + Send + Sync + 'static {
    /// Returns whether the supplied API key exists.
    async fn is_api_key_valid(&self, key: Uuid) -> Result<bool, PortError>;

    /// Lists every book summary stored in the catalog.
    async fn list_books(&self) -> Result<Vec<BookSummary>, PortError>;

    /// Loads the full details for a single book.
    async fn get_book(&self, id: i64) -> Result<Option<BookDetails>, PortError>;

    /// Creates a new book and returns the stored record.
    async fn create_book(&self, input: CreateBook) -> Result<BookDetails, PortError>;

    /// Updates an existing book and returns the stored record.
    async fn update_book(&self, input: UpdateBook) -> Result<BookDetails, PortError>;

    /// Deletes an existing book.
    async fn delete_book(&self, id: i64) -> Result<bool, PortError>;

    /// Lists every author stored in the catalog.
    async fn list_authors(&self) -> Result<Vec<Author>, PortError>;

    /// Loads a single author by identifier.
    async fn get_author(&self, id: i64) -> Result<Option<Author>, PortError>;

    /// Creates a new author and returns the stored record.
    async fn create_author(&self, input: CreateAuthor) -> Result<Author, PortError>;

    /// Updates an existing author and returns the stored record.
    async fn update_author(&self, input: UpdateAuthor) -> Result<Author, PortError>;

    /// Deletes an existing author.
    async fn delete_author(&self, id: i64) -> Result<bool, PortError>;

    /// Lists books associated with a single author.
    async fn list_books_by_author(&self, author_id: i64) -> Result<Vec<BookSummary>, PortError>;

    /// Creates a book-author association.
    async fn add_book_author(&self, link: BookAuthorLink) -> Result<(), PortError>;

    /// Removes a book-author association.
    async fn remove_book_author(&self, author_id: i64, book_id: i64) -> Result<bool, PortError>;

    /// Lists every stored tag.
    async fn list_tags(&self) -> Result<Vec<Tag>, PortError>;

    /// Lists books associated with a normalized tag.
    async fn list_books_by_tag(&self, tag: &str) -> Result<Vec<BookSummary>, PortError>;

    /// Creates a book-tag association, creating the tag when needed.
    async fn add_book_tag(&self, link: BookTagLink) -> Result<Tag, PortError>;

    /// Removes a book-tag association.
    async fn remove_book_tag(&self, book_id: i64, tag_id: i64) -> Result<bool, PortError>;

    /// Lists every admin user without credential hashes.
    async fn list_admins(&self) -> Result<Vec<AdminUser>, PortError>;

    /// Loads an admin account by identifier.
    async fn get_admin_account_by_id(&self, id: i64) -> Result<Option<AdminAccount>, PortError>;

    /// Loads an admin account by username.
    async fn get_admin_account_by_username(
        &self,
        username: &str,
    ) -> Result<Option<AdminAccount>, PortError>;

    /// Creates a new admin account.
    async fn create_admin(
        &self,
        username: String,
        password_hash: String,
        must_change_password: bool,
    ) -> Result<AdminUser, PortError>;

    /// Updates an existing admin account.
    async fn update_admin(&self, input: StoredAdminUpdate) -> Result<AdminUser, PortError>;

    /// Deletes an admin account.
    async fn delete_admin(&self, id: i64) -> Result<bool, PortError>;

    /// Updates the password for an admin account.
    async fn update_admin_password(
        &self,
        id: i64,
        password_hash: String,
        must_change_password: bool,
    ) -> Result<(), PortError>;
}

/// Hashes and verifies admin passwords.
pub trait PasswordManager: Clone + Send + Sync + 'static {
    /// Hashes a plain text password for storage.
    fn hash_password(&self, password: &str) -> Result<String, PortError>;

    /// Verifies a plain text password against a stored hash.
    fn verify_password(&self, password: &str, password_hash: &str) -> Result<bool, PortError>;
}
