use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::{
    db,
    error::{AppError, AppResult},
    models::{
        Author, AuthorPayload, Book, BookAuthorAssociationPayload, BookPayload,
        BookTagAssociationPayload,
    },
    state::AppState,
};

pub async fn list_books(State(state): State<AppState>) -> AppResult<Json<Vec<Book>>> {
    Ok(Json(db::list_books(&state.pool).await?))
}

pub async fn get_book(State(state): State<AppState>, Path(id): Path<i64>) -> AppResult<Json<Book>> {
    let book = db::get_book(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("book not found"))?;
    Ok(Json(book))
}

pub async fn create_book(
    State(state): State<AppState>,
    Json(payload): Json<BookPayload>,
) -> AppResult<(StatusCode, Json<Book>)> {
    let book = db::create_book(&state.pool, payload).await?;
    Ok((StatusCode::CREATED, Json(book)))
}

pub async fn update_book(
    State(state): State<AppState>,
    Json(payload): Json<BookPayload>,
) -> AppResult<Json<Book>> {
    Ok(Json(db::update_book(&state.pool, payload).await?))
}

pub async fn delete_book(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    if db::delete_book(&state.pool, id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::not_found("book not found"))
    }
}

pub async fn list_authors(State(state): State<AppState>) -> AppResult<Json<Vec<Author>>> {
    Ok(Json(db::list_authors(&state.pool).await?))
}

pub async fn get_author(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<Json<Author>> {
    let author = db::get_author(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("author not found"))?;
    Ok(Json(author))
}

pub async fn create_author(
    State(state): State<AppState>,
    Json(payload): Json<AuthorPayload>,
) -> AppResult<(StatusCode, Json<Author>)> {
    let author = db::create_author(&state.pool, payload).await?;
    Ok((StatusCode::CREATED, Json(author)))
}

pub async fn update_author(
    State(state): State<AppState>,
    Json(payload): Json<AuthorPayload>,
) -> AppResult<Json<Author>> {
    Ok(Json(db::update_author(&state.pool, payload).await?))
}

pub async fn delete_author(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    if db::delete_author(&state.pool, id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::not_found("author not found"))
    }
}

pub async fn books_by_author(
    State(state): State<AppState>,
    Path(author_id): Path<i64>,
) -> AppResult<Json<Vec<Book>>> {
    Ok(Json(db::books_by_author(&state.pool, author_id).await?))
}

pub async fn create_book_author_association(
    State(state): State<AppState>,
    Json(payload): Json<BookAuthorAssociationPayload>,
) -> AppResult<StatusCode> {
    db::create_book_author_association(&state.pool, payload.book_id, payload.author_id).await?;
    Ok(StatusCode::CREATED)
}

pub async fn delete_book_author_association(
    State(state): State<AppState>,
    Path((author_id, book_id)): Path<(i64, i64)>,
) -> AppResult<StatusCode> {
    if db::delete_book_author_association(&state.pool, author_id, book_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::not_found("book-author association not found"))
    }
}

pub async fn books_by_tag(
    State(state): State<AppState>,
    Path(tag): Path<String>,
) -> AppResult<Json<Vec<Book>>> {
    Ok(Json(db::books_by_tag(&state.pool, &tag).await?))
}

pub async fn create_book_tag_association(
    State(state): State<AppState>,
    Json(payload): Json<BookTagAssociationPayload>,
) -> AppResult<StatusCode> {
    db::create_book_tag_association(&state.pool, payload.book_id, &payload.tag).await?;
    Ok(StatusCode::CREATED)
}

pub async fn delete_book_tag_association(
    State(state): State<AppState>,
    Path((book_id, tag_id)): Path<(i64, i64)>,
) -> AppResult<StatusCode> {
    if db::delete_book_tag_association(&state.pool, book_id, tag_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::not_found("book-tag association not found"))
    }
}
