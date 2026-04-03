//! SQLx-backed repository implementations for the bookstore service.

use async_trait::async_trait;
use bookstore_domain::{
    AdminAccount, AdminUser, Author, BookAuthorLink, BookDetails, BookSummary, BookTagLink,
    CatalogRepository, CreateAuthor, CreateBook, PortError, StoredAdminUpdate, Tag, UpdateAuthor,
    UpdateBook,
};
use sqlx::{FromRow, Row, SqlitePool, Transaction, sqlite::SqliteRow};
use tracing::{error, instrument, warn};
use uuid::Uuid;

/// Stores and retrieves bookstore data from SQLite.
#[derive(Clone, Debug)]
pub struct SqliteRepository {
    pool: SqlitePool,
}

impl SqliteRepository {
    /// Creates a new repository that uses the supplied SQLite pool.
    ///
    /// The function is pure.
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Returns the underlying SQLite pool.
    ///
    /// The function is pure.
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    async fn book_summary_for_id(&self, id: i64, title: String) -> Result<BookSummary, PortError> {
        let authors = self.load_authors_for_book(id).await?;
        let tags = self.load_tags_for_book(id).await?;
        Ok(BookSummary { id, title, authors, tags })
    }

    async fn load_book_row(&self, id: i64) -> Result<Option<BookRow>, PortError> {
        let query = sqlx::query_as::<_, BookRow>(
            "SELECT id, title, subtitle, description, isbn FROM books WHERE id = ?1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await;
        match query {
            Ok(row) => Ok(row),
            Err(error) => {
                error!(?error, book_id = id, "failed to load book row");
                Err(PortError::Internal)
            }
        }
    }

    async fn load_authors_for_book(&self, book_id: i64) -> Result<Vec<Author>, PortError> {
        let query = sqlx::query_as::<_, AuthorRow>(
            r#"
            SELECT authors.id, authors.name
            FROM authors
            INNER JOIN book_authors ON book_authors.author_id = authors.id
            WHERE book_authors.book_id = ?1
            ORDER BY authors.name
            "#,
        )
        .bind(book_id)
        .fetch_all(&self.pool)
        .await;
        match query {
            Ok(rows) => Ok(rows.into_iter().map(Author::from).collect()),
            Err(error) => {
                error!(?error, book_id, "failed to load book authors");
                Err(PortError::Internal)
            }
        }
    }

    async fn load_tags_for_book(&self, book_id: i64) -> Result<Vec<Tag>, PortError> {
        let query = sqlx::query_as::<_, TagRow>(
            r#"
            SELECT tags.id, tags.tag
            FROM tags
            INNER JOIN book_tags ON book_tags.tag_id = tags.id
            WHERE book_tags.book_id = ?1
            ORDER BY tags.tag
            "#,
        )
        .bind(book_id)
        .fetch_all(&self.pool)
        .await;
        match query {
            Ok(rows) => Ok(rows.into_iter().map(Tag::from).collect()),
            Err(error) => {
                error!(?error, book_id, "failed to load book tags");
                Err(PortError::Internal)
            }
        }
    }

    async fn ensure_author_exists(
        transaction: &mut Transaction<'_, sqlx::Sqlite>,
        author_id: i64,
    ) -> Result<(), PortError> {
        let query = sqlx::query("SELECT 1 FROM authors WHERE id = ?1")
            .bind(author_id)
            .fetch_optional(&mut **transaction)
            .await;
        match query {
            Ok(Some(_)) => Ok(()),
            Ok(None) => Err(PortError::NotFound("author")),
            Err(error) => {
                error!(?error, author_id, "failed to verify author existence");
                Err(PortError::Internal)
            }
        }
    }

    async fn ensure_book_exists(
        transaction: &mut Transaction<'_, sqlx::Sqlite>,
        book_id: i64,
    ) -> Result<(), PortError> {
        let query = sqlx::query("SELECT 1 FROM books WHERE id = ?1")
            .bind(book_id)
            .fetch_optional(&mut **transaction)
            .await;
        match query {
            Ok(Some(_)) => Ok(()),
            Ok(None) => Err(PortError::NotFound("book")),
            Err(error) => {
                error!(?error, book_id, "failed to verify book existence");
                Err(PortError::Internal)
            }
        }
    }

    async fn attach_authors(
        transaction: &mut Transaction<'_, sqlx::Sqlite>,
        book_id: i64,
        author_ids: &[i64],
    ) -> Result<(), PortError> {
        for author_id in author_ids {
            Self::ensure_author_exists(transaction, *author_id).await?;
            let result = sqlx::query(
                "INSERT OR IGNORE INTO book_authors (book_id, author_id) VALUES (?1, ?2)",
            )
            .bind(book_id)
            .bind(author_id)
            .execute(&mut **transaction)
            .await;
            if let Err(error) = result {
                error!(?error, book_id, author_id, "failed to insert book-author link");
                return Err(PortError::Internal);
            }
        }
        Ok(())
    }

    async fn attach_tags(
        transaction: &mut Transaction<'_, sqlx::Sqlite>,
        book_id: i64,
        tags: &[String],
    ) -> Result<(), PortError> {
        for tag in tags {
            let tag_id = Self::upsert_tag(transaction, tag).await?.id;
            let result = sqlx::query(
                "INSERT OR IGNORE INTO book_tags (book_id, tag_id) VALUES (?1, ?2)",
            )
            .bind(book_id)
            .bind(tag_id)
            .execute(&mut **transaction)
            .await;
            if let Err(error) = result {
                error!(?error, book_id, tag_id, "failed to insert book-tag link");
                return Err(PortError::Internal);
            }
        }
        Ok(())
    }

    async fn upsert_tag(
        transaction: &mut Transaction<'_, sqlx::Sqlite>,
        tag: &str,
    ) -> Result<Tag, PortError> {
        let insert = sqlx::query("INSERT OR IGNORE INTO tags (tag) VALUES (?1)")
            .bind(tag)
            .execute(&mut **transaction)
            .await;
        if let Err(error) = insert {
            error!(?error, tag, "failed to upsert tag");
            return Err(PortError::Internal);
        }

        let query = sqlx::query_as::<_, TagRow>("SELECT id, tag FROM tags WHERE tag = ?1")
            .bind(tag)
            .fetch_one(&mut **transaction)
            .await;
        match query {
            Ok(row) => Ok(row.into()),
            Err(error) => {
                error!(?error, tag, "failed to load upserted tag");
                Err(PortError::Internal)
            }
        }
    }

}

#[async_trait]
impl CatalogRepository for SqliteRepository {
    #[instrument(skip(self))]
    async fn is_api_key_valid(&self, key: Uuid) -> Result<bool, PortError> {
        let query = sqlx::query("SELECT 1 FROM api_keys WHERE key = ?1")
            .bind(key.to_string())
            .fetch_optional(&self.pool)
            .await;
        match query {
            Ok(row) => Ok(row.is_some()),
            Err(error) => {
                error!(?error, %key, "failed to validate API key");
                Err(PortError::Internal)
            }
        }
    }

    #[instrument(skip(self))]
    async fn list_books(&self) -> Result<Vec<BookSummary>, PortError> {
        let rows = sqlx::query_as::<_, BookListRow>("SELECT id, title FROM books ORDER BY title")
            .fetch_all(&self.pool)
            .await;
        let rows = match rows {
            Ok(rows) => rows,
            Err(error) => {
                error!(?error, "failed to list book rows");
                return Err(PortError::Internal);
            }
        };

        let mut books = Vec::with_capacity(rows.len());
        for row in rows {
            books.push(self.book_summary_for_id(row.id, row.title).await?);
        }
        Ok(books)
    }

    #[instrument(skip(self))]
    async fn get_book(&self, id: i64) -> Result<Option<BookDetails>, PortError> {
        let Some(row) = self.load_book_row(id).await? else {
            return Ok(None);
        };
        let authors = self.load_authors_for_book(id).await?;
        let tags = self.load_tags_for_book(id).await?;
        Ok(Some(BookDetails {
            id: row.id,
            title: row.title,
            subtitle: row.subtitle,
            description: row.description,
            isbn: row.isbn,
            authors,
            tags,
        }))
    }

    #[instrument(skip(self))]
    async fn create_book(&self, input: CreateBook) -> Result<BookDetails, PortError> {
        let mut transaction = match self.pool.begin().await {
            Ok(transaction) => transaction,
            Err(error) => {
                error!(?error, "failed to start transaction for create_book");
                return Err(PortError::Unavailable);
            }
        };

        let insert = sqlx::query(
            "INSERT INTO books (title, subtitle, description, isbn) VALUES (?1, ?2, ?3, ?4)",
        )
        .bind(&input.title)
        .bind(&input.subtitle)
        .bind(&input.description)
        .bind(&input.isbn)
        .execute(&mut *transaction)
        .await;
        let book_id = match insert {
            Ok(result) => result.last_insert_rowid(),
            Err(error) => {
                error!(?error, title = input.title, "failed to insert book");
                return Err(PortError::Internal);
            }
        };

        Self::attach_authors(&mut transaction, book_id, &input.author_ids).await?;
        Self::attach_tags(&mut transaction, book_id, &input.tags).await?;

        if let Err(error) = transaction.commit().await {
            error!(?error, book_id, "failed to commit create_book transaction");
            return Err(PortError::Unavailable);
        }

        match self.get_book(book_id).await? {
            Some(book) => Ok(book),
            None => Err(PortError::NotFound("book")),
        }
    }

    #[instrument(skip(self))]
    async fn update_book(&self, input: UpdateBook) -> Result<BookDetails, PortError> {
        let mut transaction = match self.pool.begin().await {
            Ok(transaction) => transaction,
            Err(error) => {
                error!(?error, book_id = input.id, "failed to start transaction for update_book");
                return Err(PortError::Unavailable);
            }
        };

        let update = sqlx::query(
            "UPDATE books SET title = ?1, subtitle = ?2, description = ?3, isbn = ?4 WHERE id = ?5",
        )
        .bind(&input.title)
        .bind(&input.subtitle)
        .bind(&input.description)
        .bind(&input.isbn)
        .bind(input.id)
        .execute(&mut *transaction)
        .await;
        let updated = match update {
            Ok(result) => result.rows_affected(),
            Err(error) => {
                error!(?error, book_id = input.id, "failed to update book");
                return Err(PortError::Internal);
            }
        };
        if updated == 0 {
            return Err(PortError::NotFound("book"));
        }

        let delete_authors = sqlx::query("DELETE FROM book_authors WHERE book_id = ?1")
            .bind(input.id)
            .execute(&mut *transaction)
            .await;
        if let Err(error) = delete_authors {
            error!(?error, book_id = input.id, "failed to delete existing book-author links");
            return Err(PortError::Internal);
        }

        let delete_tags = sqlx::query("DELETE FROM book_tags WHERE book_id = ?1")
            .bind(input.id)
            .execute(&mut *transaction)
            .await;
        if let Err(error) = delete_tags {
            error!(?error, book_id = input.id, "failed to delete existing book-tag links");
            return Err(PortError::Internal);
        }

        Self::attach_authors(&mut transaction, input.id, &input.author_ids).await?;
        Self::attach_tags(&mut transaction, input.id, &input.tags).await?;

        if let Err(error) = transaction.commit().await {
            error!(?error, book_id = input.id, "failed to commit update_book transaction");
            return Err(PortError::Unavailable);
        }

        match self.get_book(input.id).await? {
            Some(book) => Ok(book),
            None => Err(PortError::NotFound("book")),
        }
    }

    #[instrument(skip(self))]
    async fn delete_book(&self, id: i64) -> Result<bool, PortError> {
        let deleted = sqlx::query("DELETE FROM books WHERE id = ?1")
            .bind(id)
            .execute(&self.pool)
            .await;
        match deleted {
            Ok(result) => Ok(result.rows_affected() > 0),
            Err(error) => {
                error!(?error, book_id = id, "failed to delete book");
                Err(PortError::Internal)
            }
        }
    }

    #[instrument(skip(self))]
    async fn list_authors(&self) -> Result<Vec<Author>, PortError> {
        let query = sqlx::query_as::<_, AuthorRow>("SELECT id, name FROM authors ORDER BY name")
            .fetch_all(&self.pool)
            .await;
        match query {
            Ok(rows) => Ok(rows.into_iter().map(Author::from).collect()),
            Err(error) => {
                error!(?error, "failed to list authors");
                Err(PortError::Internal)
            }
        }
    }

    #[instrument(skip(self))]
    async fn get_author(&self, id: i64) -> Result<Option<Author>, PortError> {
        let query = sqlx::query_as::<_, AuthorRow>("SELECT id, name FROM authors WHERE id = ?1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await;
        match query {
            Ok(row) => Ok(row.map(Author::from)),
            Err(error) => {
                error!(?error, author_id = id, "failed to get author");
                Err(PortError::Internal)
            }
        }
    }

    #[instrument(skip(self))]
    async fn create_author(&self, input: CreateAuthor) -> Result<Author, PortError> {
        let insert = sqlx::query("INSERT INTO authors (name) VALUES (?1)")
            .bind(&input.name)
            .execute(&self.pool)
            .await;
        let author_id = match insert {
            Ok(result) => result.last_insert_rowid(),
            Err(error) => {
                if is_unique_violation(&error) {
                    warn!(?error, name = input.name, "author already exists");
                    return Err(PortError::Conflict("author"));
                }
                error!(?error, name = input.name, "failed to create author");
                return Err(PortError::Internal);
            }
        };

        match self.get_author(author_id).await? {
            Some(author) => Ok(author),
            None => Err(PortError::NotFound("author")),
        }
    }

    #[instrument(skip(self))]
    async fn update_author(&self, input: UpdateAuthor) -> Result<Author, PortError> {
        let update = sqlx::query("UPDATE authors SET name = ?1 WHERE id = ?2")
            .bind(&input.name)
            .bind(input.id)
            .execute(&self.pool)
            .await;
        let rows_affected = match update {
            Ok(result) => result.rows_affected(),
            Err(error) => {
                if is_unique_violation(&error) {
                    warn!(?error, author_id = input.id, "author update conflicts with existing name");
                    return Err(PortError::Conflict("author"));
                }
                error!(?error, author_id = input.id, "failed to update author");
                return Err(PortError::Internal);
            }
        };
        if rows_affected == 0 {
            return Err(PortError::NotFound("author"));
        }

        match self.get_author(input.id).await? {
            Some(author) => Ok(author),
            None => Err(PortError::NotFound("author")),
        }
    }

    #[instrument(skip(self))]
    async fn delete_author(&self, id: i64) -> Result<bool, PortError> {
        let deleted = sqlx::query("DELETE FROM authors WHERE id = ?1")
            .bind(id)
            .execute(&self.pool)
            .await;
        match deleted {
            Ok(result) => Ok(result.rows_affected() > 0),
            Err(error) => {
                error!(?error, author_id = id, "failed to delete author");
                Err(PortError::Internal)
            }
        }
    }

    #[instrument(skip(self))]
    async fn list_books_by_author(&self, author_id: i64) -> Result<Vec<BookSummary>, PortError> {
        if self.get_author(author_id).await?.is_none() {
            return Err(PortError::NotFound("author"));
        }
        let rows = sqlx::query_as::<_, BookListRow>(
            r#"
            SELECT books.id, books.title
            FROM books
            INNER JOIN book_authors ON book_authors.book_id = books.id
            WHERE book_authors.author_id = ?1
            ORDER BY books.title
            "#,
        )
        .bind(author_id)
        .fetch_all(&self.pool)
        .await;
        let rows = match rows {
            Ok(rows) => rows,
            Err(error) => {
                error!(?error, author_id, "failed to list books by author");
                return Err(PortError::Internal);
            }
        };
        let mut books = Vec::with_capacity(rows.len());
        for row in rows {
            books.push(self.book_summary_for_id(row.id, row.title).await?);
        }
        Ok(books)
    }

    #[instrument(skip(self))]
    async fn add_book_author(&self, link: BookAuthorLink) -> Result<(), PortError> {
        let mut transaction = match self.pool.begin().await {
            Ok(transaction) => transaction,
            Err(error) => {
                error!(?error, "failed to start transaction for add_book_author");
                return Err(PortError::Unavailable);
            }
        };
        Self::ensure_book_exists(&mut transaction, link.book_id).await?;
        Self::ensure_author_exists(&mut transaction, link.author_id).await?;
        let insert = sqlx::query(
            "INSERT OR IGNORE INTO book_authors (book_id, author_id) VALUES (?1, ?2)",
        )
        .bind(link.book_id)
        .bind(link.author_id)
        .execute(&mut *transaction)
        .await;
        if let Err(error) = insert {
            error!(?error, book_id = link.book_id, author_id = link.author_id, "failed to add book-author link");
            return Err(PortError::Internal);
        }
        if let Err(error) = transaction.commit().await {
            error!(?error, book_id = link.book_id, author_id = link.author_id, "failed to commit book-author association");
            return Err(PortError::Unavailable);
        }
        Ok(())
    }

    #[instrument(skip(self))]
    async fn remove_book_author(&self, author_id: i64, book_id: i64) -> Result<bool, PortError> {
        let deleted = sqlx::query(
            "DELETE FROM book_authors WHERE author_id = ?1 AND book_id = ?2",
        )
        .bind(author_id)
        .bind(book_id)
        .execute(&self.pool)
        .await;
        match deleted {
            Ok(result) => Ok(result.rows_affected() > 0),
            Err(error) => {
                error!(?error, author_id, book_id, "failed to remove book-author link");
                Err(PortError::Internal)
            }
        }
    }

    #[instrument(skip(self))]
    async fn list_tags(&self) -> Result<Vec<Tag>, PortError> {
        let query = sqlx::query_as::<_, TagRow>("SELECT id, tag FROM tags ORDER BY tag")
            .fetch_all(&self.pool)
            .await;
        match query {
            Ok(rows) => Ok(rows.into_iter().map(Tag::from).collect()),
            Err(error) => {
                error!(?error, "failed to list tags");
                Err(PortError::Internal)
            }
        }
    }

    #[instrument(skip(self))]
    async fn list_books_by_tag(&self, tag: &str) -> Result<Vec<BookSummary>, PortError> {
        let rows = sqlx::query_as::<_, BookListRow>(
            r#"
            SELECT books.id, books.title
            FROM books
            INNER JOIN book_tags ON book_tags.book_id = books.id
            INNER JOIN tags ON tags.id = book_tags.tag_id
            WHERE tags.tag = ?1
            ORDER BY books.title
            "#,
        )
        .bind(tag)
        .fetch_all(&self.pool)
        .await;
        let rows = match rows {
            Ok(rows) => rows,
            Err(error) => {
                error!(?error, tag, "failed to list books by tag");
                return Err(PortError::Internal);
            }
        };
        let mut books = Vec::with_capacity(rows.len());
        for row in rows {
            books.push(self.book_summary_for_id(row.id, row.title).await?);
        }
        Ok(books)
    }

    #[instrument(skip(self))]
    async fn add_book_tag(&self, link: BookTagLink) -> Result<Tag, PortError> {
        let mut transaction = match self.pool.begin().await {
            Ok(transaction) => transaction,
            Err(error) => {
                error!(?error, "failed to start transaction for add_book_tag");
                return Err(PortError::Unavailable);
            }
        };
        Self::ensure_book_exists(&mut transaction, link.book_id).await?;
        let tag = Self::upsert_tag(&mut transaction, &link.tag).await?;
        let insert = sqlx::query("INSERT OR IGNORE INTO book_tags (book_id, tag_id) VALUES (?1, ?2)")
            .bind(link.book_id)
            .bind(tag.id)
            .execute(&mut *transaction)
            .await;
        if let Err(error) = insert {
            error!(?error, book_id = link.book_id, tag_id = tag.id, "failed to add book-tag link");
            return Err(PortError::Internal);
        }
        if let Err(error) = transaction.commit().await {
            error!(?error, book_id = link.book_id, tag_id = tag.id, "failed to commit book-tag association");
            return Err(PortError::Unavailable);
        }
        Ok(tag)
    }

    #[instrument(skip(self))]
    async fn remove_book_tag(&self, book_id: i64, tag_id: i64) -> Result<bool, PortError> {
        let deleted = sqlx::query("DELETE FROM book_tags WHERE book_id = ?1 AND tag_id = ?2")
            .bind(book_id)
            .bind(tag_id)
            .execute(&self.pool)
            .await;
        match deleted {
            Ok(result) => Ok(result.rows_affected() > 0),
            Err(error) => {
                error!(?error, book_id, tag_id, "failed to remove book-tag link");
                Err(PortError::Internal)
            }
        }
    }

    #[instrument(skip(self))]
    async fn list_admins(&self) -> Result<Vec<AdminUser>, PortError> {
        let query = sqlx::query_as::<_, AdminUserRow>(
            "SELECT id, username, must_change_password FROM admins ORDER BY username",
        )
        .fetch_all(&self.pool)
        .await;
        match query {
            Ok(rows) => Ok(rows.into_iter().map(AdminUser::from).collect()),
            Err(error) => {
                error!(?error, "failed to list admins");
                Err(PortError::Internal)
            }
        }
    }

    #[instrument(skip(self))]
    async fn get_admin_account_by_id(&self, id: i64) -> Result<Option<AdminAccount>, PortError> {
        let query = sqlx::query_as::<_, AdminRow>(
            "SELECT id, username, password_hash, must_change_password FROM admins WHERE id = ?1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await;
        match query {
            Ok(row) => Ok(row.map(AdminAccount::from)),
            Err(error) => {
                error!(?error, admin_id = id, "failed to get admin account by id");
                Err(PortError::Internal)
            }
        }
    }

    #[instrument(skip(self))]
    async fn get_admin_account_by_username(
        &self,
        username: &str,
    ) -> Result<Option<AdminAccount>, PortError> {
        let query = sqlx::query_as::<_, AdminRow>(
            "SELECT id, username, password_hash, must_change_password FROM admins WHERE username = ?1",
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await;
        match query {
            Ok(row) => Ok(row.map(AdminAccount::from)),
            Err(error) => {
                error!(?error, username, "failed to get admin account by username");
                Err(PortError::Internal)
            }
        }
    }

    #[instrument(skip(self))]
    async fn create_admin(
        &self,
        username: String,
        password_hash: String,
        must_change_password: bool,
    ) -> Result<AdminUser, PortError> {
        let insert = sqlx::query(
            "INSERT INTO admins (username, password_hash, must_change_password) VALUES (?1, ?2, ?3)",
        )
        .bind(&username)
        .bind(&password_hash)
        .bind(must_change_password as i64)
        .execute(&self.pool)
        .await;
        let admin_id = match insert {
            Ok(result) => result.last_insert_rowid(),
            Err(error) => {
                if is_unique_violation(&error) {
                    warn!(?error, username, "admin username already exists");
                    return Err(PortError::Conflict("admin"));
                }
                error!(?error, username, "failed to create admin");
                return Err(PortError::Internal);
            }
        };

        let account = self.get_admin_account_by_id(admin_id).await?;
        match account {
            Some(account) => Ok(AdminUser {
                id: account.id,
                username: account.username,
                must_change_password: account.must_change_password,
            }),
            None => Err(PortError::NotFound("admin")),
        }
    }

    #[instrument(skip(self))]
    async fn update_admin(&self, input: StoredAdminUpdate) -> Result<AdminUser, PortError> {
        let password_hash = input.password_hash.as_deref();
        let update = sqlx::query(
            r#"
            UPDATE admins
            SET username = ?1,
                password_hash = COALESCE(?2, password_hash),
                must_change_password = ?3
            WHERE id = ?4
            "#,
        )
        .bind(&input.username)
        .bind(password_hash)
        .bind(input.must_change_password as i64)
        .bind(input.id)
        .execute(&self.pool)
        .await;
        let rows_affected = match update {
            Ok(result) => result.rows_affected(),
            Err(error) => {
                if is_unique_violation(&error) {
                    warn!(?error, admin_id = input.id, "admin update conflicts with existing username");
                    return Err(PortError::Conflict("admin"));
                }
                error!(?error, admin_id = input.id, "failed to update admin");
                return Err(PortError::Internal);
            }
        };
        if rows_affected == 0 {
            return Err(PortError::NotFound("admin"));
        }

        let account = self.get_admin_account_by_id(input.id).await?;
        match account {
            Some(account) => Ok(AdminUser {
                id: account.id,
                username: account.username,
                must_change_password: account.must_change_password,
            }),
            None => Err(PortError::NotFound("admin")),
        }
    }

    #[instrument(skip(self))]
    async fn delete_admin(&self, id: i64) -> Result<bool, PortError> {
        let deleted = sqlx::query("DELETE FROM admins WHERE id = ?1")
            .bind(id)
            .execute(&self.pool)
            .await;
        match deleted {
            Ok(result) => Ok(result.rows_affected() > 0),
            Err(error) => {
                error!(?error, admin_id = id, "failed to delete admin");
                Err(PortError::Internal)
            }
        }
    }

    #[instrument(skip(self))]
    async fn update_admin_password(
        &self,
        id: i64,
        password_hash: String,
        must_change_password: bool,
    ) -> Result<(), PortError> {
        let update = sqlx::query(
            "UPDATE admins SET password_hash = ?1, must_change_password = ?2 WHERE id = ?3",
        )
        .bind(password_hash)
        .bind(must_change_password as i64)
        .bind(id)
        .execute(&self.pool)
        .await;
        match update {
            Ok(result) if result.rows_affected() > 0 => Ok(()),
            Ok(_) => Err(PortError::NotFound("admin")),
            Err(error) => {
                error!(?error, admin_id = id, "failed to update admin password");
                Err(PortError::Internal)
            }
        }
    }
}

#[derive(Debug)]
struct BookRow {
    id: i64,
    title: String,
    subtitle: Option<String>,
    description: String,
    isbn: String,
}

#[derive(Debug)]
struct BookListRow {
    id: i64,
    title: String,
}

#[derive(Debug)]
struct AuthorRow {
    id: i64,
    name: String,
}

#[derive(Debug)]
struct TagRow {
    id: i64,
    tag: String,
}

#[derive(Debug)]
struct AdminRow {
    id: i64,
    username: String,
    password_hash: String,
    must_change_password: i64,
}

#[derive(Debug)]
struct AdminUserRow {
    id: i64,
    username: String,
    must_change_password: i64,
}

impl<'r> FromRow<'r, SqliteRow> for BookRow {
    fn from_row(row: &'r SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            title: row.try_get("title")?,
            subtitle: row.try_get("subtitle")?,
            description: row.try_get("description")?,
            isbn: row.try_get("isbn")?,
        })
    }
}

impl<'r> FromRow<'r, SqliteRow> for BookListRow {
    fn from_row(row: &'r SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            title: row.try_get("title")?,
        })
    }
}

impl<'r> FromRow<'r, SqliteRow> for AuthorRow {
    fn from_row(row: &'r SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
        })
    }
}

impl<'r> FromRow<'r, SqliteRow> for TagRow {
    fn from_row(row: &'r SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            tag: row.try_get("tag")?,
        })
    }
}

impl<'r> FromRow<'r, SqliteRow> for AdminRow {
    fn from_row(row: &'r SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            username: row.try_get("username")?,
            password_hash: row.try_get("password_hash")?,
            must_change_password: row.try_get("must_change_password")?,
        })
    }
}

impl<'r> FromRow<'r, SqliteRow> for AdminUserRow {
    fn from_row(row: &'r SqliteRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            username: row.try_get("username")?,
            must_change_password: row.try_get("must_change_password")?,
        })
    }
}

impl From<AuthorRow> for Author {
    fn from(value: AuthorRow) -> Self {
        Self {
            id: value.id,
            name: value.name,
        }
    }
}

impl From<TagRow> for Tag {
    fn from(value: TagRow) -> Self {
        Self {
            id: value.id,
            tag: value.tag,
        }
    }
}

impl From<AdminRow> for AdminAccount {
    fn from(value: AdminRow) -> Self {
        Self {
            id: value.id,
            username: value.username,
            password_hash: value.password_hash,
            must_change_password: value.must_change_password != 0,
        }
    }
}

impl From<AdminUserRow> for AdminUser {
    fn from(value: AdminUserRow) -> Self {
        Self {
            id: value.id,
            username: value.username,
            must_change_password: value.must_change_password != 0,
        }
    }
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    match error {
        sqlx::Error::Database(database_error) => database_error.message().contains("UNIQUE"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use bookstore_domain::{CatalogRepository, CreateAuthor, CreateBook};
    use sqlx::SqlitePool;

    use super::SqliteRepository;

    /// Verifies that book creation writes related authors and tags.
    #[tokio::test]
    async fn creates_books_with_associations() {
        let pool = SqlitePool::connect("sqlite::memory:")
            .await
            .expect("sqlite pool should connect");
        sqlx::query("PRAGMA foreign_keys = ON")
            .execute(&pool)
            .await
            .expect("foreign keys should be enabled");
        sqlx::query(
            r#"
            CREATE TABLE books (id INTEGER PRIMARY KEY, title TEXT NOT NULL, subtitle TEXT, description TEXT NOT NULL, isbn TEXT NOT NULL);
            CREATE TABLE authors (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE);
            CREATE TABLE book_authors (book_id INTEGER NOT NULL, author_id INTEGER NOT NULL, PRIMARY KEY (book_id, author_id));
            CREATE TABLE tags (id INTEGER PRIMARY KEY, tag TEXT NOT NULL UNIQUE);
            CREATE TABLE book_tags (book_id INTEGER NOT NULL, tag_id INTEGER NOT NULL, PRIMARY KEY (book_id, tag_id));
            CREATE TABLE api_keys (key TEXT PRIMARY KEY);
            CREATE TABLE admins (id INTEGER PRIMARY KEY, username TEXT NOT NULL UNIQUE, password_hash TEXT NOT NULL, must_change_password INTEGER NOT NULL DEFAULT 0);
            "#,
        )
        .execute(&pool)
        .await
        .expect("schema should be created");

        let repository = SqliteRepository::new(pool.clone());
        let author = repository
            .create_author(CreateAuthor {
                name: "Author One".to_owned(),
            })
            .await
            .expect("author should be created");

        let book = repository
            .create_book(CreateBook {
                title: "Book".to_owned(),
                subtitle: None,
                description: "Description".to_owned(),
                isbn: "123".to_owned(),
                author_ids: vec![author.id],
                tags: vec!["rust".to_owned()],
            })
            .await
            .expect("book should be created");

        assert_eq!(book.authors.len(), 1);
        assert_eq!(book.tags.len(), 1);
        assert_eq!(book.tags[0].tag, "rust");
    }
}
