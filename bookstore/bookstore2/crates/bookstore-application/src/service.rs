//! Application service orchestration for bookstore use cases.

use bookstore_domain::{
    AdminLogin, AdminPasswordChange, AdminUser, Author, BookAuthorLink, BookDetails, BookSummary,
    BookTagLink, CatalogRepository, CreateAdmin, CreateAuthor, CreateBook, PasswordManager,
    StoredAdminUpdate, Tag, UpdateAdmin, UpdateAuthor, UpdateBook, ValidationError,
    normalize_tag,
};
use tracing::{error, info, instrument, warn};
use uuid::Uuid;

use crate::ApplicationError;

/// Coordinates bookstore use cases across domain ports.
#[derive(Clone)]
pub struct BookstoreService<R, P> {
    repository: R,
    password_manager: P,
}

impl<R, P> BookstoreService<R, P>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    /// Creates a new application service using compile-time dependency injection.
    ///
    /// The function is pure.
    pub fn new(repository: R, password_manager: P) -> Self {
        Self {
            repository,
            password_manager,
        }
    }

    /// Verifies that an API key is present in storage.
    ///
    /// Returns `ApplicationError::Unauthorized` when the key is unknown.
    #[instrument(skip(self))]
    pub async fn authorize_api_key(&self, key: Uuid) -> Result<(), ApplicationError> {
        let is_valid = self.repository.is_api_key_valid(key).await.map_err(|error| {
            error!(?error, "failed to validate API key");
            ApplicationError::from(error)
        })?;

        if is_valid {
            return Ok(());
        }

        info!("rejected unknown API key");
        Err(ApplicationError::Unauthorized)
    }

    /// Lists all books using the summary projection.
    #[instrument(skip(self))]
    pub async fn list_books(&self) -> Result<Vec<BookSummary>, ApplicationError> {
        self.repository.list_books().await.map_err(|error| {
            error!(?error, "failed to list books");
            ApplicationError::from(error)
        })
    }

    /// Loads a single book by identifier.
    ///
    /// Returns `ApplicationError::NotFound` when the book does not exist.
    #[instrument(skip(self))]
    pub async fn get_book(&self, id: i64) -> Result<BookDetails, ApplicationError> {
        require_positive_id("id", id)?;
        let book = self.repository.get_book(id).await.map_err(|error| {
            error!(?error, book_id = id, "failed to load book");
            ApplicationError::from(error)
        })?;
        book.ok_or(ApplicationError::NotFound("book"))
    }

    /// Creates a new book with its author and tag associations.
    #[instrument(skip(self))]
    pub async fn create_book(&self, input: CreateBook) -> Result<BookDetails, ApplicationError> {
        let input = input.validate()?;
        self.repository.create_book(input).await.map_err(|error| {
            error!(?error, "failed to create book");
            ApplicationError::from(error)
        })
    }

    /// Updates an existing book and replaces its associations.
    #[instrument(skip(self))]
    pub async fn update_book(&self, input: UpdateBook) -> Result<BookDetails, ApplicationError> {
        let input = input.validate()?;
        let book_id = input.id;
        self.repository.update_book(input).await.map_err(|error| {
            error!(?error, book_id, "failed to update book");
            ApplicationError::from(error)
        })
    }

    /// Deletes a book and its join-table associations.
    ///
    /// Returns `ApplicationError::NotFound` when the book does not exist.
    #[instrument(skip(self))]
    pub async fn delete_book(&self, id: i64) -> Result<(), ApplicationError> {
        require_positive_id("id", id)?;
        let deleted = self.repository.delete_book(id).await.map_err(|error| {
            error!(?error, book_id = id, "failed to delete book");
            ApplicationError::from(error)
        })?;
        if deleted {
            return Ok(());
        }
        Err(ApplicationError::NotFound("book"))
    }

    /// Lists all authors.
    #[instrument(skip(self))]
    pub async fn list_authors(&self) -> Result<Vec<Author>, ApplicationError> {
        self.repository.list_authors().await.map_err(|error| {
            error!(?error, "failed to list authors");
            ApplicationError::from(error)
        })
    }

    /// Loads a single author by identifier.
    ///
    /// Returns `ApplicationError::NotFound` when the author does not exist.
    #[instrument(skip(self))]
    pub async fn get_author(&self, id: i64) -> Result<Author, ApplicationError> {
        require_positive_id("id", id)?;
        let author = self.repository.get_author(id).await.map_err(|error| {
            error!(?error, author_id = id, "failed to load author");
            ApplicationError::from(error)
        })?;
        author.ok_or(ApplicationError::NotFound("author"))
    }

    /// Creates a new author.
    #[instrument(skip(self))]
    pub async fn create_author(&self, input: CreateAuthor) -> Result<Author, ApplicationError> {
        let input = input.validate()?;
        self.repository.create_author(input).await.map_err(|error| {
            error!(?error, "failed to create author");
            ApplicationError::from(error)
        })
    }

    /// Updates an existing author.
    #[instrument(skip(self))]
    pub async fn update_author(&self, input: UpdateAuthor) -> Result<Author, ApplicationError> {
        let input = input.validate()?;
        let author_id = input.id;
        self.repository.update_author(input).await.map_err(|error| {
            error!(?error, author_id, "failed to update author");
            ApplicationError::from(error)
        })
    }

    /// Deletes an author and any book associations that reference it.
    ///
    /// Returns `ApplicationError::NotFound` when the author does not exist.
    #[instrument(skip(self))]
    pub async fn delete_author(&self, id: i64) -> Result<(), ApplicationError> {
        require_positive_id("id", id)?;
        let deleted = self.repository.delete_author(id).await.map_err(|error| {
            error!(?error, author_id = id, "failed to delete author");
            ApplicationError::from(error)
        })?;
        if deleted {
            return Ok(());
        }
        Err(ApplicationError::NotFound("author"))
    }

    /// Lists all books associated with the supplied author identifier.
    #[instrument(skip(self))]
    pub async fn list_books_by_author(
        &self,
        author_id: i64,
    ) -> Result<Vec<BookSummary>, ApplicationError> {
        require_positive_id("author_id", author_id)?;
        self.repository
            .list_books_by_author(author_id)
            .await
            .map_err(|error| {
                error!(?error, author_id, "failed to list books by author");
                ApplicationError::from(error)
            })
    }

    /// Creates a single book-author association.
    #[instrument(skip(self))]
    pub async fn add_book_author(&self, link: BookAuthorLink) -> Result<(), ApplicationError> {
        let link = link.validate()?;
        self.repository.add_book_author(link).await.map_err(|error| {
            error!(?error, "failed to create book-author association");
            ApplicationError::from(error)
        })
    }

    /// Removes a single book-author association.
    ///
    /// Returns `ApplicationError::NotFound` when the association does not exist.
    #[instrument(skip(self))]
    pub async fn remove_book_author(
        &self,
        author_id: i64,
        book_id: i64,
    ) -> Result<(), ApplicationError> {
        require_positive_id("author_id", author_id)?;
        require_positive_id("book_id", book_id)?;
        let deleted = self
            .repository
            .remove_book_author(author_id, book_id)
            .await
            .map_err(|error| {
                error!(?error, author_id, book_id, "failed to remove book-author association");
                ApplicationError::from(error)
            })?;
        if deleted {
            return Ok(());
        }
        Err(ApplicationError::NotFound("book_author"))
    }

    /// Lists all stored tags.
    #[instrument(skip(self))]
    pub async fn list_tags(&self) -> Result<Vec<Tag>, ApplicationError> {
        self.repository.list_tags().await.map_err(|error| {
            error!(?error, "failed to list tags");
            ApplicationError::from(error)
        })
    }

    /// Lists books associated with the supplied tag.
    #[instrument(skip(self))]
    pub async fn list_books_by_tag(&self, tag: String) -> Result<Vec<BookSummary>, ApplicationError> {
        let tag = normalize_tag(tag)?;
        self.repository.list_books_by_tag(&tag).await.map_err(|error| {
            error!(?error, tag, "failed to list books by tag");
            ApplicationError::from(error)
        })
    }

    /// Creates a single book-tag association, creating the tag if needed.
    #[instrument(skip(self))]
    pub async fn add_book_tag(&self, link: BookTagLink) -> Result<Tag, ApplicationError> {
        let link = link.validate()?;
        self.repository.add_book_tag(link).await.map_err(|error| {
            error!(?error, "failed to create book-tag association");
            ApplicationError::from(error)
        })
    }

    /// Removes a single book-tag association.
    ///
    /// Returns `ApplicationError::NotFound` when the association does not exist.
    #[instrument(skip(self))]
    pub async fn remove_book_tag(&self, book_id: i64, tag_id: i64) -> Result<(), ApplicationError> {
        require_positive_id("book_id", book_id)?;
        require_positive_id("tag_id", tag_id)?;
        let deleted = self
            .repository
            .remove_book_tag(book_id, tag_id)
            .await
            .map_err(|error| {
                error!(?error, book_id, tag_id, "failed to remove book-tag association");
                ApplicationError::from(error)
            })?;
        if deleted {
            return Ok(());
        }
        Err(ApplicationError::NotFound("book_tag"))
    }

    /// Lists all admins.
    #[instrument(skip(self))]
    pub async fn list_admins(&self) -> Result<Vec<AdminUser>, ApplicationError> {
        self.repository.list_admins().await.map_err(|error| {
            error!(?error, "failed to list admins");
            ApplicationError::from(error)
        })
    }

    /// Loads a single admin profile by identifier.
    ///
    /// Returns `ApplicationError::NotFound` when the admin does not exist.
    #[instrument(skip(self))]
    pub async fn get_admin(&self, id: i64) -> Result<AdminUser, ApplicationError> {
        require_positive_id("id", id)?;
        let account = self
            .repository
            .get_admin_account_by_id(id)
            .await
            .map_err(|error| {
                error!(?error, admin_id = id, "failed to load admin account");
                ApplicationError::from(error)
            })?;
        let account = account.ok_or(ApplicationError::NotFound("admin"))?;
        Ok(AdminUser {
            id: account.id,
            username: account.username,
            must_change_password: account.must_change_password,
        })
    }

    /// Authenticates an admin login attempt.
    ///
    /// Returns `ApplicationError::AuthenticationFailed` when the username or password is invalid.
    #[instrument(skip(self))]
    pub async fn authenticate_admin(&self, login: AdminLogin) -> Result<AdminUser, ApplicationError> {
        let login = login.validate()?;
        let maybe_account = self
            .repository
            .get_admin_account_by_username(&login.username)
            .await
            .map_err(|error| {
                error!(?error, username = login.username, "failed to load admin account by username");
                ApplicationError::from(error)
            })?;

        let Some(account) = maybe_account else {
            info!(username = login.username, "admin login failed");
            return Err(ApplicationError::AuthenticationFailed);
        };

        let verified = self
            .password_manager
            .verify_password(&login.password, &account.password_hash)
            .map_err(|error| {
                error!(?error, admin_id = account.id, "failed to verify admin password");
                ApplicationError::from(error)
            })?;
        if !verified {
            info!(admin_id = account.id, "admin login failed");
            return Err(ApplicationError::AuthenticationFailed);
        }

        Ok(AdminUser {
            id: account.id,
            username: account.username,
            must_change_password: account.must_change_password,
        })
    }

    /// Creates a new admin account.
    #[instrument(skip(self))]
    pub async fn create_admin(&self, input: CreateAdmin) -> Result<AdminUser, ApplicationError> {
        let input = input.validate()?;
        let password_hash = self
            .password_manager
            .hash_password(&input.password)
            .map_err(|error| {
                error!(?error, username = input.username, "failed to hash admin password");
                ApplicationError::from(error)
            })?;
        self.repository
            .create_admin(input.username, password_hash, false)
            .await
            .map_err(|error| {
                error!(?error, "failed to create admin");
                ApplicationError::from(error)
            })
    }

    /// Updates an existing admin account and optionally its password.
    #[instrument(skip(self))]
    pub async fn update_admin(&self, input: UpdateAdmin) -> Result<AdminUser, ApplicationError> {
        let input = input.validate()?;
        let existing = self
            .repository
            .get_admin_account_by_id(input.id)
            .await
            .map_err(|error| {
                error!(?error, admin_id = input.id, "failed to load admin for update");
                ApplicationError::from(error)
            })?
            .ok_or(ApplicationError::NotFound("admin"))?;

        let password_hash = match input.password {
            Some(password) => Some(
                self.password_manager
                    .hash_password(&password)
                    .map_err(|error| {
                        error!(?error, admin_id = input.id, "failed to hash updated admin password");
                        ApplicationError::from(error)
                    })?,
            ),
            None => None,
        };
        let must_change_password = if password_hash.is_some() {
            false
        } else {
            existing.must_change_password
        };

        self.repository
            .update_admin(StoredAdminUpdate {
                id: input.id,
                username: input.username,
                password_hash,
                must_change_password,
            })
            .await
            .map_err(|error| {
                error!(?error, admin_id = input.id, "failed to update admin");
                ApplicationError::from(error)
            })
    }

    /// Deletes an admin account when the caller is not deleting themself.
    ///
    /// Returns `ApplicationError::Forbidden` when the caller targets their own account.
    #[instrument(skip(self))]
    pub async fn delete_admin(
        &self,
        acting_admin_id: i64,
        target_admin_id: i64,
    ) -> Result<(), ApplicationError> {
        require_positive_id("acting_admin_id", acting_admin_id)?;
        require_positive_id("target_admin_id", target_admin_id)?;
        if acting_admin_id == target_admin_id {
            warn!(acting_admin_id, "admin attempted to delete self");
            return Err(ApplicationError::Forbidden(
                "admins cannot delete themselves",
            ));
        }

        let deleted = self
            .repository
            .delete_admin(target_admin_id)
            .await
            .map_err(|error| {
                error!(?error, target_admin_id, "failed to delete admin");
                ApplicationError::from(error)
            })?;
        if deleted {
            return Ok(());
        }
        Err(ApplicationError::NotFound("admin"))
    }

    /// Changes an admin password and clears the first-login requirement.
    ///
    /// Returns `ApplicationError::AuthenticationFailed` when the current password is incorrect.
    #[instrument(skip(self))]
    pub async fn change_admin_password(
        &self,
        change: AdminPasswordChange,
    ) -> Result<AdminUser, ApplicationError> {
        let change = change.validate()?;
        let account = self
            .repository
            .get_admin_account_by_id(change.admin_id)
            .await
            .map_err(|error| {
                error!(?error, admin_id = change.admin_id, "failed to load admin for password change");
                ApplicationError::from(error)
            })?
            .ok_or(ApplicationError::NotFound("admin"))?;

        let verified = self
            .password_manager
            .verify_password(&change.current_password, &account.password_hash)
            .map_err(|error| {
                error!(?error, admin_id = change.admin_id, "failed to verify current password");
                ApplicationError::from(error)
            })?;
        if !verified {
            info!(admin_id = change.admin_id, "admin supplied incorrect current password");
            return Err(ApplicationError::AuthenticationFailed);
        }

        let password_hash = self
            .password_manager
            .hash_password(&change.new_password)
            .map_err(|error| {
                error!(?error, admin_id = change.admin_id, "failed to hash replacement password");
                ApplicationError::from(error)
            })?;
        self.repository
            .update_admin_password(change.admin_id, password_hash, false)
            .await
            .map_err(|error| {
                error!(?error, admin_id = change.admin_id, "failed to store replacement password");
                ApplicationError::from(error)
            })?;

        self.get_admin(change.admin_id).await
    }
}

fn require_positive_id(field: &'static str, value: i64) -> Result<(), ApplicationError> {
    if value <= 0 {
        return Err(ApplicationError::Validation(ValidationError::InvalidId(field)));
    }
    Ok(())
}
