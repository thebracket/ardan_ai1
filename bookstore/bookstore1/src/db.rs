use std::{collections::HashSet, str::FromStr};

use sqlx::{
    Sqlite, SqlitePool, Transaction,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

use crate::{
    error::{AppError, AppResult},
    models::{
        AdminRecord, AdminSummary, Author, AuthorPayload, Book, BookPayload, BookRecord, TagRecord,
    },
};

pub async fn init_pool(database_url: &str) -> AppResult<SqlitePool> {
    let options = SqliteConnectOptions::from_str(database_url)
        .map_err(|error| AppError::internal(format!("invalid DATABASE_URL: {error}")))?
        .create_if_missing(true)
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&pool)
        .await?;

    Ok(pool)
}

pub async fn run_migrations(pool: &SqlitePool) -> AppResult<()> {
    sqlx::migrate!("./migrations").run(pool).await?;
    Ok(())
}

pub async fn list_books(pool: &SqlitePool) -> AppResult<Vec<Book>> {
    let records = sqlx::query_as::<_, BookRecord>(
        r#"
        SELECT id, title, sub_title, description, isbn
        FROM books
        ORDER BY id DESC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut books = Vec::with_capacity(records.len());
    for record in records {
        books.push(build_book(pool, record).await?);
    }

    Ok(books)
}

pub async fn get_book(pool: &SqlitePool, id: i64) -> AppResult<Option<Book>> {
    let record = sqlx::query_as::<_, BookRecord>(
        r#"
        SELECT id, title, sub_title, description, isbn
        FROM books
        WHERE id = ?
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    match record {
        Some(record) => Ok(Some(build_book(pool, record).await?)),
        None => Ok(None),
    }
}

pub async fn create_book(pool: &SqlitePool, payload: BookPayload) -> AppResult<Book> {
    let input = normalize_book_payload(payload)?;
    let mut tx = pool.begin().await?;

    let result = sqlx::query(
        r#"
        INSERT INTO books (title, sub_title, description, isbn)
        VALUES (?, ?, ?, ?)
        "#,
    )
    .bind(&input.title)
    .bind(&input.sub_title)
    .bind(&input.description)
    .bind(&input.isbn)
    .execute(&mut *tx)
    .await
    .map_err(map_sqlx_error)?;

    let book_id = result.last_insert_rowid();

    if let Some(author_ids) = &input.author_ids {
        replace_book_authors(&mut tx, book_id, author_ids).await?;
    }

    if let Some(tags) = &input.tags {
        replace_book_tags(&mut tx, book_id, tags).await?;
    }

    tx.commit().await?;

    get_book(pool, book_id)
        .await?
        .ok_or_else(|| AppError::internal("created book could not be loaded"))
}

pub async fn update_book(pool: &SqlitePool, payload: BookPayload) -> AppResult<Book> {
    let id = payload
        .id
        .ok_or_else(|| AppError::bad_request("book id is required for update"))?;
    let input = normalize_book_payload(payload)?;
    let mut tx = pool.begin().await?;

    ensure_book_exists(&mut tx, id).await?;

    let updated = sqlx::query(
        r#"
        UPDATE books
        SET title = ?, sub_title = ?, description = ?, isbn = ?
        WHERE id = ?
        "#,
    )
    .bind(&input.title)
    .bind(&input.sub_title)
    .bind(&input.description)
    .bind(&input.isbn)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(map_sqlx_error)?;

    if updated.rows_affected() == 0 {
        return Err(AppError::not_found("book not found"));
    }

    if let Some(author_ids) = &input.author_ids {
        replace_book_authors(&mut tx, id, author_ids).await?;
    }

    if let Some(tags) = &input.tags {
        replace_book_tags(&mut tx, id, tags).await?;
    }

    tx.commit().await?;

    get_book(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("book not found"))
}

pub async fn delete_book(pool: &SqlitePool, id: i64) -> AppResult<bool> {
    let result = sqlx::query("DELETE FROM books WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn list_authors(pool: &SqlitePool) -> AppResult<Vec<Author>> {
    sqlx::query_as::<_, Author>(
        r#"
        SELECT id, name
        FROM authors
        ORDER BY name, id
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(Into::into)
}

pub async fn get_author(pool: &SqlitePool, id: i64) -> AppResult<Option<Author>> {
    sqlx::query_as::<_, Author>(
        r#"
        SELECT id, name
        FROM authors
        WHERE id = ?
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(Into::into)
}

pub async fn create_author(pool: &SqlitePool, payload: AuthorPayload) -> AppResult<Author> {
    let name = normalize_required_field("name", &payload.name)?;
    let result = sqlx::query("INSERT INTO authors (name) VALUES (?)")
        .bind(&name)
        .execute(pool)
        .await
        .map_err(map_sqlx_error)?;
    let id = result.last_insert_rowid();
    get_author(pool, id)
        .await?
        .ok_or_else(|| AppError::internal("created author could not be loaded"))
}

pub async fn update_author(pool: &SqlitePool, payload: AuthorPayload) -> AppResult<Author> {
    let id = payload
        .id
        .ok_or_else(|| AppError::bad_request("author id is required for update"))?;
    let name = normalize_required_field("name", &payload.name)?;
    let result = sqlx::query("UPDATE authors SET name = ? WHERE id = ?")
        .bind(&name)
        .bind(id)
        .execute(pool)
        .await
        .map_err(map_sqlx_error)?;
    if result.rows_affected() == 0 {
        return Err(AppError::not_found("author not found"));
    }
    get_author(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("author not found"))
}

pub async fn delete_author(pool: &SqlitePool, id: i64) -> AppResult<bool> {
    let result = sqlx::query("DELETE FROM authors WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn books_by_author(pool: &SqlitePool, author_id: i64) -> AppResult<Vec<Book>> {
    ensure_author_exists_pool(pool, author_id).await?;
    let records = sqlx::query_as::<_, BookRecord>(
        r#"
        SELECT b.id, b.title, b.sub_title, b.description, b.isbn
        FROM books b
        INNER JOIN book_authors ba ON ba.book_id = b.id
        WHERE ba.author_id = ?
        ORDER BY b.id DESC
        "#,
    )
    .bind(author_id)
    .fetch_all(pool)
    .await?;

    let mut books = Vec::with_capacity(records.len());
    for record in records {
        books.push(build_book(pool, record).await?);
    }
    Ok(books)
}

pub async fn create_book_author_association(
    pool: &SqlitePool,
    book_id: i64,
    author_id: i64,
) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    ensure_book_exists(&mut tx, book_id).await?;
    ensure_author_exists(&mut tx, author_id).await?;
    sqlx::query("INSERT INTO book_authors (book_id, author_id) VALUES (?, ?)")
        .bind(book_id)
        .bind(author_id)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx_error)?;
    tx.commit().await?;
    Ok(())
}

pub async fn delete_book_author_association(
    pool: &SqlitePool,
    author_id: i64,
    book_id: i64,
) -> AppResult<bool> {
    let result = sqlx::query("DELETE FROM book_authors WHERE author_id = ? AND book_id = ?")
        .bind(author_id)
        .bind(book_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn books_by_tag(pool: &SqlitePool, raw_tag: &str) -> AppResult<Vec<Book>> {
    let tag = normalize_tag(raw_tag)?;
    let records = sqlx::query_as::<_, BookRecord>(
        r#"
        SELECT b.id, b.title, b.sub_title, b.description, b.isbn
        FROM books b
        INNER JOIN book_tags bt ON bt.book_id = b.id
        INNER JOIN tags t ON t.id = bt.tag_id
        WHERE t.tag = ?
        ORDER BY b.id DESC
        "#,
    )
    .bind(&tag)
    .fetch_all(pool)
    .await?;

    let mut books = Vec::with_capacity(records.len());
    for record in records {
        books.push(build_book(pool, record).await?);
    }
    Ok(books)
}

pub async fn create_book_tag_association(
    pool: &SqlitePool,
    book_id: i64,
    raw_tag: &str,
) -> AppResult<()> {
    let tag = normalize_tag(raw_tag)?;
    let mut tx = pool.begin().await?;
    ensure_book_exists(&mut tx, book_id).await?;
    let tag_id = get_or_create_tag(&mut tx, &tag).await?;
    sqlx::query("INSERT INTO book_tags (book_id, tag_id) VALUES (?, ?)")
        .bind(book_id)
        .bind(tag_id)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx_error)?;
    tx.commit().await?;
    Ok(())
}

pub async fn delete_book_tag_association(
    pool: &SqlitePool,
    book_id: i64,
    tag_id: i64,
) -> AppResult<bool> {
    let result = sqlx::query("DELETE FROM book_tags WHERE book_id = ? AND tag_id = ?")
        .bind(book_id)
        .bind(tag_id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn get_book_tags(pool: &SqlitePool, book_id: i64) -> AppResult<Vec<TagRecord>> {
    sqlx::query_as::<_, TagRecord>(
        r#"
        SELECT t.id, t.tag
        FROM tags t
        INNER JOIN book_tags bt ON bt.tag_id = t.id
        WHERE bt.book_id = ?
        ORDER BY t.tag
        "#,
    )
    .bind(book_id)
    .fetch_all(pool)
    .await
    .map_err(Into::into)
}

pub async fn list_admins(pool: &SqlitePool) -> AppResult<Vec<AdminSummary>> {
    sqlx::query_as::<_, AdminSummary>(
        r#"
        SELECT id, username
        FROM admins
        ORDER BY username, id
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(Into::into)
}

pub async fn get_admin(pool: &SqlitePool, id: i64) -> AppResult<Option<AdminSummary>> {
    sqlx::query_as::<_, AdminSummary>(
        r#"
        SELECT id, username
        FROM admins
        WHERE id = ?
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(Into::into)
}

pub async fn get_admin_record(pool: &SqlitePool, id: i64) -> AppResult<Option<AdminRecord>> {
    sqlx::query_as::<_, AdminRecord>(
        r#"
        SELECT id, username, password_hash
        FROM admins
        WHERE id = ?
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(Into::into)
}

pub async fn get_admin_by_username(
    pool: &SqlitePool,
    username: &str,
) -> AppResult<Option<AdminRecord>> {
    sqlx::query_as::<_, AdminRecord>(
        r#"
        SELECT id, username, password_hash
        FROM admins
        WHERE username = ?
        "#,
    )
    .bind(username)
    .fetch_optional(pool)
    .await
    .map_err(Into::into)
}

pub async fn create_admin(
    pool: &SqlitePool,
    username: &str,
    password_hash: &str,
) -> AppResult<AdminSummary> {
    let username = normalize_required_field("username", username)?;
    let result = sqlx::query("INSERT INTO admins (username, password_hash) VALUES (?, ?)")
        .bind(&username)
        .bind(password_hash)
        .execute(pool)
        .await
        .map_err(map_sqlx_error)?;
    let id = result.last_insert_rowid();
    get_admin(pool, id)
        .await?
        .ok_or_else(|| AppError::internal("created admin could not be loaded"))
}

pub async fn update_admin(
    pool: &SqlitePool,
    id: i64,
    username: &str,
    password_hash: Option<&str>,
) -> AppResult<AdminSummary> {
    let username = normalize_required_field("username", username)?;
    let result = if let Some(password_hash) = password_hash {
        sqlx::query("UPDATE admins SET username = ?, password_hash = ? WHERE id = ?")
            .bind(&username)
            .bind(password_hash)
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_sqlx_error)?
    } else {
        sqlx::query("UPDATE admins SET username = ? WHERE id = ?")
            .bind(&username)
            .bind(id)
            .execute(pool)
            .await
            .map_err(map_sqlx_error)?
    };

    if result.rows_affected() == 0 {
        return Err(AppError::not_found("admin user not found"));
    }

    get_admin(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("admin user not found"))
}

pub async fn delete_admin(pool: &SqlitePool, id: i64) -> AppResult<bool> {
    let result = sqlx::query("DELETE FROM admins WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

async fn build_book(pool: &SqlitePool, record: BookRecord) -> AppResult<Book> {
    let authors = sqlx::query_as::<_, Author>(
        r#"
        SELECT a.id, a.name
        FROM authors a
        INNER JOIN book_authors ba ON ba.author_id = a.id
        WHERE ba.book_id = ?
        ORDER BY a.name, a.id
        "#,
    )
    .bind(record.id)
    .fetch_all(pool)
    .await?;

    let tags = sqlx::query_scalar::<_, String>(
        r#"
        SELECT t.tag
        FROM tags t
        INNER JOIN book_tags bt ON bt.tag_id = t.id
        WHERE bt.book_id = ?
        ORDER BY t.tag
        "#,
    )
    .bind(record.id)
    .fetch_all(pool)
    .await?;

    Ok(Book {
        id: record.id,
        title: record.title,
        sub_title: record.sub_title,
        description: record.description,
        isbn: record.isbn,
        authors,
        tags,
    })
}

async fn replace_book_authors(
    tx: &mut Transaction<'_, Sqlite>,
    book_id: i64,
    author_ids: &[i64],
) -> AppResult<()> {
    sqlx::query("DELETE FROM book_authors WHERE book_id = ?")
        .bind(book_id)
        .execute(&mut **tx)
        .await?;

    for author_id in author_ids {
        ensure_author_exists(tx, *author_id).await?;
        sqlx::query("INSERT INTO book_authors (book_id, author_id) VALUES (?, ?)")
            .bind(book_id)
            .bind(*author_id)
            .execute(&mut **tx)
            .await
            .map_err(map_sqlx_error)?;
    }

    Ok(())
}

async fn replace_book_tags(
    tx: &mut Transaction<'_, Sqlite>,
    book_id: i64,
    tags: &[String],
) -> AppResult<()> {
    sqlx::query("DELETE FROM book_tags WHERE book_id = ?")
        .bind(book_id)
        .execute(&mut **tx)
        .await?;

    for tag in tags {
        let tag_id = get_or_create_tag(tx, tag).await?;
        sqlx::query("INSERT INTO book_tags (book_id, tag_id) VALUES (?, ?)")
            .bind(book_id)
            .bind(tag_id)
            .execute(&mut **tx)
            .await
            .map_err(map_sqlx_error)?;
    }

    Ok(())
}

async fn get_or_create_tag(tx: &mut Transaction<'_, Sqlite>, tag: &str) -> AppResult<i64> {
    sqlx::query("INSERT OR IGNORE INTO tags (tag) VALUES (?)")
        .bind(tag)
        .execute(&mut **tx)
        .await
        .map_err(map_sqlx_error)?;

    let tag_id = sqlx::query_scalar::<_, i64>("SELECT id FROM tags WHERE tag = ?")
        .bind(tag)
        .fetch_one(&mut **tx)
        .await?;

    Ok(tag_id)
}

async fn ensure_book_exists(tx: &mut Transaction<'_, Sqlite>, book_id: i64) -> AppResult<()> {
    let exists = sqlx::query("SELECT id FROM books WHERE id = ?")
        .bind(book_id)
        .fetch_optional(&mut **tx)
        .await?;
    if exists.is_none() {
        return Err(AppError::not_found("book not found"));
    }
    Ok(())
}

async fn ensure_author_exists(tx: &mut Transaction<'_, Sqlite>, author_id: i64) -> AppResult<()> {
    let exists = sqlx::query("SELECT id FROM authors WHERE id = ?")
        .bind(author_id)
        .fetch_optional(&mut **tx)
        .await?;
    if exists.is_none() {
        return Err(AppError::not_found("author not found"));
    }
    Ok(())
}

async fn ensure_author_exists_pool(pool: &SqlitePool, author_id: i64) -> AppResult<()> {
    let exists = sqlx::query("SELECT id FROM authors WHERE id = ?")
        .bind(author_id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::not_found("author not found"));
    }
    Ok(())
}

fn normalize_required_field(field_name: &str, value: &str) -> AppResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!(
            "{field_name} must not be empty"
        )));
    }
    Ok(trimmed.to_string())
}

fn normalize_tag(raw_tag: &str) -> AppResult<String> {
    let trimmed = raw_tag.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("tag must not be empty"));
    }
    if trimmed.chars().any(char::is_whitespace) {
        return Err(AppError::bad_request("tag must be a single lowercase word"));
    }
    Ok(trimmed.to_lowercase())
}

fn map_sqlx_error(error: sqlx::Error) -> AppError {
    match &error {
        sqlx::Error::Database(db_error) if db_error.is_unique_violation() => {
            AppError::conflict(db_error.message())
        }
        sqlx::Error::Database(db_error) if db_error.is_foreign_key_violation() => {
            AppError::bad_request("referenced record does not exist")
        }
        _ => AppError::Sqlx(error),
    }
}

struct NormalizedBookPayload {
    title: String,
    sub_title: String,
    description: String,
    isbn: String,
    author_ids: Option<Vec<i64>>,
    tags: Option<Vec<String>>,
}

fn normalize_book_payload(payload: BookPayload) -> AppResult<NormalizedBookPayload> {
    let title = normalize_required_field("title", &payload.title)?;
    let sub_title = payload.sub_title.trim().to_string();
    let description = payload.description.trim().to_string();
    let isbn = payload.isbn.trim().to_string();

    let author_ids = payload.author_ids.map(|ids| {
        let mut seen = HashSet::new();
        ids.into_iter()
            .filter(|id| seen.insert(*id))
            .collect::<Vec<_>>()
    });

    let tags = match payload.tags {
        Some(tags) => {
            let mut seen = HashSet::new();
            let mut normalized = Vec::new();
            for tag in tags {
                let tag = normalize_tag(&tag)?;
                if seen.insert(tag.clone()) {
                    normalized.push(tag);
                }
            }
            Some(normalized)
        }
        None => None,
    };

    Ok(NormalizedBookPayload {
        title,
        sub_title,
        description,
        isbn,
        author_ids,
        tags,
    })
}
