use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow)]
pub struct BookRecord {
    pub id: i64,
    pub title: String,
    pub sub_title: String,
    pub description: String,
    pub isbn: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookPayload {
    pub id: Option<i64>,
    pub title: String,
    pub sub_title: String,
    pub description: String,
    pub isbn: String,
    #[serde(default)]
    pub author_ids: Option<Vec<i64>>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub sub_title: String,
    pub description: String,
    pub isbn: String,
    pub authors: Vec<Author>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Author {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorPayload {
    pub id: Option<i64>,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookAuthorAssociationPayload {
    pub book_id: i64,
    pub author_id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookTagAssociationPayload {
    pub book_id: i64,
    pub tag: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct TagRecord {
    pub id: i64,
    pub tag: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct AdminRecord {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct AdminSummary {
    pub id: i64,
    pub username: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoginForm {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BookForm {
    pub title: String,
    pub sub_title: String,
    pub description: String,
    pub isbn: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuthorForm {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AdminUserForm {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BookAuthorForm {
    pub author_id: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BookTagForm {
    pub tag: String,
}
