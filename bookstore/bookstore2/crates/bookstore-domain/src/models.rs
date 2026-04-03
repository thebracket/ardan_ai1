//! Domain entities and input models for the bookstore service.

use uuid::Uuid;

use crate::error::ValidationError;

/// Represents an author stored by the catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Author {
    /// The unique author identifier.
    pub id: i64,
    /// The display name for the author.
    pub name: String,
}

/// Represents a tag stored by the catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    /// The unique tag identifier.
    pub id: i64,
    /// The normalized lowercase tag value.
    pub tag: String,
}

/// Represents a summary view of a book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookSummary {
    /// The unique book identifier.
    pub id: i64,
    /// The primary book title.
    pub title: String,
    /// The authors associated with the book.
    pub authors: Vec<Author>,
    /// The tags associated with the book.
    pub tags: Vec<Tag>,
}

/// Represents the full book details returned by the catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookDetails {
    /// The unique book identifier.
    pub id: i64,
    /// The primary book title.
    pub title: String,
    /// The optional subtitle shown with the book.
    pub subtitle: Option<String>,
    /// The longer book description.
    pub description: String,
    /// The ISBN value for the book.
    pub isbn: String,
    /// The authors associated with the book.
    pub authors: Vec<Author>,
    /// The tags associated with the book.
    pub tags: Vec<Tag>,
}

/// Represents the payload needed to create a book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateBook {
    /// The primary book title.
    pub title: String,
    /// The optional subtitle shown with the book.
    pub subtitle: Option<String>,
    /// The longer book description.
    pub description: String,
    /// The ISBN value for the book.
    pub isbn: String,
    /// The author identifiers to associate with the book.
    pub author_ids: Vec<i64>,
    /// The tags to associate with the book.
    pub tags: Vec<String>,
}

/// Represents the payload needed to update a book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateBook {
    /// The unique book identifier.
    pub id: i64,
    /// The primary book title.
    pub title: String,
    /// The optional subtitle shown with the book.
    pub subtitle: Option<String>,
    /// The longer book description.
    pub description: String,
    /// The ISBN value for the book.
    pub isbn: String,
    /// The author identifiers to associate with the book.
    pub author_ids: Vec<i64>,
    /// The tags to associate with the book.
    pub tags: Vec<String>,
}

/// Represents the payload needed to create an author.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateAuthor {
    /// The display name for the author.
    pub name: String,
}

/// Represents the payload needed to update an author.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateAuthor {
    /// The unique author identifier.
    pub id: i64,
    /// The updated display name for the author.
    pub name: String,
}

/// Represents a request to associate a book with an author.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookAuthorLink {
    /// The unique book identifier.
    pub book_id: i64,
    /// The unique author identifier.
    pub author_id: i64,
}

/// Represents a request to associate a book with a tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookTagLink {
    /// The unique book identifier.
    pub book_id: i64,
    /// The normalized tag value to associate.
    pub tag: String,
}

/// Represents an admin account without its password hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdminUser {
    /// The unique admin identifier.
    pub id: i64,
    /// The login username.
    pub username: String,
    /// Whether the admin must change their password before using the site.
    pub must_change_password: bool,
}

/// Represents a stored admin account including credentials metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdminAccount {
    /// The unique admin identifier.
    pub id: i64,
    /// The login username.
    pub username: String,
    /// The stored password hash.
    pub password_hash: String,
    /// Whether the admin must change their password before using the site.
    pub must_change_password: bool,
}

/// Represents the payload needed to create an admin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateAdmin {
    /// The login username.
    pub username: String,
    /// The plain text password that will be hashed before storage.
    pub password: String,
}

/// Represents the payload needed to update an admin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateAdmin {
    /// The unique admin identifier.
    pub id: i64,
    /// The updated login username.
    pub username: String,
    /// The optional plain text password to replace the current password.
    pub password: Option<String>,
}

/// Represents an authenticated admin login attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdminLogin {
    /// The login username.
    pub username: String,
    /// The plain text password provided for login.
    pub password: String,
}

/// Represents a password change submitted by an admin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdminPasswordChange {
    /// The unique admin identifier.
    pub admin_id: i64,
    /// The current plain text password.
    pub current_password: String,
    /// The replacement plain text password.
    pub new_password: String,
}

/// Represents a repository-specific admin update using an already-hashed password.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredAdminUpdate {
    /// The unique admin identifier.
    pub id: i64,
    /// The updated login username.
    pub username: String,
    /// The optional already-hashed password to replace the current password.
    pub password_hash: Option<String>,
    /// Whether the admin must change their password before using the site.
    pub must_change_password: bool,
}

/// Represents a stored API key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiKeyRecord {
    /// The UUID value stored in the database.
    pub key: Uuid,
}

impl CreateBook {
    /// Validates and normalizes the create-book payload.
    ///
    /// Inputs are consumed and trimmed where applicable. The returned value contains normalized tags.
    pub fn validate(mut self) -> Result<Self, ValidationError> {
        self.title = required_text("title", self.title)?;
        self.subtitle = optional_text(self.subtitle);
        self.description = required_text("description", self.description)?;
        self.isbn = required_text("isbn", self.isbn)?;
        self.author_ids = normalized_ids("author_ids", self.author_ids)?;
        self.tags = normalized_tags(self.tags)?;
        Ok(self)
    }
}

impl UpdateBook {
    /// Validates and normalizes the update-book payload.
    ///
    /// Inputs are consumed and trimmed where applicable. The returned value contains normalized tags.
    pub fn validate(mut self) -> Result<Self, ValidationError> {
        require_positive_id("id", self.id)?;
        self.title = required_text("title", self.title)?;
        self.subtitle = optional_text(self.subtitle);
        self.description = required_text("description", self.description)?;
        self.isbn = required_text("isbn", self.isbn)?;
        self.author_ids = normalized_ids("author_ids", self.author_ids)?;
        self.tags = normalized_tags(self.tags)?;
        Ok(self)
    }
}

impl CreateAuthor {
    /// Validates and normalizes the create-author payload.
    ///
    /// Inputs are consumed and trimmed where applicable.
    pub fn validate(mut self) -> Result<Self, ValidationError> {
        self.name = required_text("name", self.name)?;
        Ok(self)
    }
}

impl UpdateAuthor {
    /// Validates and normalizes the update-author payload.
    ///
    /// Inputs are consumed and trimmed where applicable.
    pub fn validate(mut self) -> Result<Self, ValidationError> {
        require_positive_id("id", self.id)?;
        self.name = required_text("name", self.name)?;
        Ok(self)
    }
}

impl BookAuthorLink {
    /// Validates the book-author association payload.
    ///
    /// The function is pure.
    pub fn validate(self) -> Result<Self, ValidationError> {
        require_positive_id("book_id", self.book_id)?;
        require_positive_id("author_id", self.author_id)?;
        Ok(self)
    }
}

impl BookTagLink {
    /// Validates and normalizes the book-tag association payload.
    ///
    /// Inputs are consumed and trimmed where applicable.
    pub fn validate(mut self) -> Result<Self, ValidationError> {
        require_positive_id("book_id", self.book_id)?;
        self.tag = normalize_tag(self.tag)?;
        Ok(self)
    }
}

impl CreateAdmin {
    /// Validates and normalizes the create-admin payload.
    ///
    /// Inputs are consumed and trimmed where applicable.
    pub fn validate(mut self) -> Result<Self, ValidationError> {
        self.username = required_text("username", self.username)?;
        self.password = required_password(self.password)?;
        Ok(self)
    }
}

impl UpdateAdmin {
    /// Validates and normalizes the update-admin payload.
    ///
    /// Inputs are consumed and trimmed where applicable. Empty passwords are treated as absent.
    pub fn validate(mut self) -> Result<Self, ValidationError> {
        require_positive_id("id", self.id)?;
        self.username = required_text("username", self.username)?;
        self.password = self.password.and_then(|password| {
            let trimmed = password.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_owned())
            }
        });
        if let Some(password) = self.password.take() {
            self.password = Some(required_password(password)?);
        }
        Ok(self)
    }
}

impl AdminLogin {
    /// Validates and normalizes the admin login payload.
    ///
    /// Inputs are consumed and trimmed where applicable.
    pub fn validate(mut self) -> Result<Self, ValidationError> {
        self.username = required_text("username", self.username)?;
        self.password = required_text("password", self.password)?;
        Ok(self)
    }
}

impl AdminPasswordChange {
    /// Validates and normalizes the admin password-change payload.
    ///
    /// Inputs are consumed and trimmed where applicable.
    pub fn validate(mut self) -> Result<Self, ValidationError> {
        require_positive_id("admin_id", self.admin_id)?;
        self.current_password = required_text("current_password", self.current_password)?;
        self.new_password = required_password(self.new_password)?;
        Ok(self)
    }
}

/// Normalizes a tag according to the lowercase single-word rules.
///
/// The function is pure.
pub fn normalize_tag(tag: String) -> Result<String, ValidationError> {
    let normalized = tag.trim().to_lowercase();
    if normalized.is_empty()
        || normalized.contains(char::is_whitespace)
        || !normalized
            .chars()
            .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-')
    {
        return Err(ValidationError::InvalidTag);
    }
    Ok(normalized)
}

fn required_text(field: &'static str, value: String) -> Result<String, ValidationError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ValidationError::MissingField(field));
    }
    Ok(trimmed.to_owned())
}

fn required_password(value: String) -> Result<String, ValidationError> {
    let trimmed = required_text("password", value)?;
    if trimmed.chars().count() < 4 {
        return Err(ValidationError::PasswordTooShort);
    }
    Ok(trimmed)
}

fn optional_text(value: Option<String>) -> Option<String> {
    value.and_then(|candidate| {
        let trimmed = candidate.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        }
    })
}

fn normalized_ids(field: &'static str, ids: Vec<i64>) -> Result<Vec<i64>, ValidationError> {
    let mut normalized = Vec::new();
    for id in ids {
        require_positive_id(field, id)?;
        if !normalized.contains(&id) {
            normalized.push(id);
        }
    }
    Ok(normalized)
}

fn normalized_tags(tags: Vec<String>) -> Result<Vec<String>, ValidationError> {
    let mut normalized = Vec::new();
    for tag in tags {
        let tag = normalize_tag(tag)?;
        if !normalized.contains(&tag) {
            normalized.push(tag);
        }
    }
    Ok(normalized)
}

fn require_positive_id(field: &'static str, value: i64) -> Result<(), ValidationError> {
    if value <= 0 {
        return Err(ValidationError::InvalidId(field));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{CreateBook, UpdateAdmin, normalize_tag};

    /// Verifies that tag normalization lowercases valid values.
    #[test]
    fn normalizes_tags() {
        let normalized = normalize_tag(" Rust ".to_owned()).expect("tag should normalize");
        assert_eq!(normalized, "rust");
    }

    /// Verifies that book validation deduplicates related values.
    #[test]
    fn deduplicates_book_relationships() {
        let book = CreateBook {
            title: "Example".to_owned(),
            subtitle: Some(" Sub ".to_owned()),
            description: "Desc".to_owned(),
            isbn: "123".to_owned(),
            author_ids: vec![2, 2, 1],
            tags: vec!["Rust".to_owned(), "rust".to_owned()],
        }
        .validate()
        .expect("book should validate");

        assert_eq!(book.author_ids, vec![2, 1]);
        assert_eq!(book.tags, vec!["rust".to_owned()]);
        assert_eq!(book.subtitle.as_deref(), Some("Sub"));
    }

    /// Verifies that empty admin passwords are treated as no password change.
    #[test]
    fn treats_empty_admin_password_as_none() {
        let admin = UpdateAdmin {
            id: 1,
            username: "admin".to_owned(),
            password: Some("   ".to_owned()),
        }
        .validate()
        .expect("admin should validate");

        assert!(admin.password.is_none());
    }
}
