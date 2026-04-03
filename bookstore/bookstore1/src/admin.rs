use std::collections::HashSet;

use askama::Template;
use axum::{
    Extension, Form,
    extract::{Path, State},
    response::{Html, IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::CookieJar;

use crate::{
    auth::{
        AdminSession, build_auth_cookie, clear_auth_cookie, hash_password, issue_admin_token,
        verify_password,
    },
    db,
    error::{AppError, AppResult},
    models::{
        AdminSummary, AdminUserForm, Author, AuthorForm, Book, BookAuthorForm, BookForm,
        BookPayload, BookTagForm, LoginForm,
    },
    state::AppState,
};

#[derive(Template)]
#[template(path = "login.html")]
struct LoginTemplate {
    page_title: &'static str,
    current_user: Option<String>,
    error: Option<String>,
    username: String,
}

#[derive(Template)]
#[template(path = "books.html")]
struct BooksTemplate {
    page_title: &'static str,
    current_user: Option<String>,
    error: Option<String>,
    books: Vec<Book>,
}

#[derive(Clone)]
struct TagView {
    id: i64,
    tag: String,
}

#[derive(Template)]
#[template(path = "book_edit.html")]
struct BookEditTemplate {
    page_title: &'static str,
    current_user: Option<String>,
    error: Option<String>,
    book: Book,
    available_authors: Vec<Author>,
    current_tags: Vec<TagView>,
}

#[derive(Clone)]
struct AuthorDetailView {
    author: Author,
    books: Vec<Book>,
}

#[derive(Template)]
#[template(path = "authors.html")]
struct AuthorsTemplate {
    page_title: &'static str,
    current_user: Option<String>,
    error: Option<String>,
    authors: Vec<Author>,
}

#[derive(Template)]
#[template(path = "author_edit.html")]
struct AuthorEditTemplate {
    page_title: &'static str,
    current_user: Option<String>,
    error: Option<String>,
    detail: AuthorDetailView,
}

#[derive(Template)]
#[template(path = "admins.html")]
struct AdminsTemplate {
    page_title: &'static str,
    current_user: Option<String>,
    error: Option<String>,
    admins: Vec<AdminSummary>,
}

#[derive(Clone)]
struct AdminDetailView {
    admin: AdminSummary,
    is_current_admin: bool,
}

#[derive(Template)]
#[template(path = "admin_edit.html")]
struct AdminEditTemplate {
    page_title: &'static str,
    current_user: Option<String>,
    error: Option<String>,
    detail: AdminDetailView,
}

pub async fn login_page() -> AppResult<Response> {
    render_login(None, String::new())
}

pub async fn login(
    State(state): State<AppState>,
    Form(form): Form<LoginForm>,
) -> AppResult<Response> {
    let Some(admin) = db::get_admin_by_username(&state.pool, form.username.trim()).await? else {
        return render_login(
            Some("Invalid username or password".to_string()),
            form.username,
        );
    };

    if !verify_password(&form.password, &admin)? {
        return render_login(
            Some("Invalid username or password".to_string()),
            form.username,
        );
    }

    let token = issue_admin_token(admin.id, &admin.username, &state.config.jwt_secret)?;
    let jar = CookieJar::new().add(build_auth_cookie(&token, state.config.secure_cookies));
    Ok((jar, Redirect::to("/admin/books")).into_response())
}

pub async fn logout(State(state): State<AppState>) -> AppResult<Response> {
    let jar = CookieJar::new().remove(clear_auth_cookie(state.config.secure_cookies));
    Ok((jar, Redirect::to("/admin/login")).into_response())
}

pub async fn admin_root() -> Redirect {
    Redirect::to("/admin/books")
}

pub async fn books_page(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
) -> AppResult<Response> {
    render_books_page(&state, &session, None).await
}

pub async fn create_book(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
    Form(form): Form<BookForm>,
) -> AppResult<Response> {
    let payload = BookPayload {
        id: None,
        title: form.title,
        sub_title: form.sub_title,
        description: form.description,
        isbn: form.isbn,
        author_ids: None,
        tags: None,
    };

    match db::create_book(&state.pool, payload).await {
        Ok(_) => Ok(Redirect::to("/admin/books").into_response()),
        Err(error) => render_books_page(&state, &session, Some(error_message(error))).await,
    }
}

pub async fn book_edit_page(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
    Path(id): Path<i64>,
) -> AppResult<Response> {
    render_book_edit_page(&state, &session, id, None).await
}

pub async fn update_book(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
    Path(id): Path<i64>,
    Form(form): Form<BookForm>,
) -> AppResult<Response> {
    let payload = BookPayload {
        id: Some(id),
        title: form.title,
        sub_title: form.sub_title,
        description: form.description,
        isbn: form.isbn,
        author_ids: None,
        tags: None,
    };

    match db::update_book(&state.pool, payload).await {
        Ok(_) => Ok(Redirect::to(&format!("/admin/books/{id}")).into_response()),
        Err(error) => render_book_edit_page(&state, &session, id, Some(error_message(error))).await,
    }
}

pub async fn delete_book(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<Response> {
    if db::delete_book(&state.pool, id).await? {
        Ok(Redirect::to("/admin/books").into_response())
    } else {
        Err(AppError::not_found("book not found"))
    }
}

pub async fn add_book_author(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
    Path(id): Path<i64>,
    Form(form): Form<BookAuthorForm>,
) -> AppResult<Response> {
    match db::create_book_author_association(&state.pool, id, form.author_id).await {
        Ok(_) => Ok(Redirect::to(&format!("/admin/books/{id}")).into_response()),
        Err(error) => render_book_edit_page(&state, &session, id, Some(error_message(error))).await,
    }
}

pub async fn remove_book_author(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
    Path((book_id, author_id)): Path<(i64, i64)>,
) -> AppResult<Response> {
    match db::delete_book_author_association(&state.pool, author_id, book_id).await {
        Ok(true) => Ok(Redirect::to(&format!("/admin/books/{book_id}")).into_response()),
        Ok(false) => {
            render_book_edit_page(
                &state,
                &session,
                book_id,
                Some("Book-author association not found".to_string()),
            )
            .await
        }
        Err(error) => {
            render_book_edit_page(&state, &session, book_id, Some(error_message(error))).await
        }
    }
}

pub async fn add_book_tag(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
    Path(id): Path<i64>,
    Form(form): Form<BookTagForm>,
) -> AppResult<Response> {
    match db::create_book_tag_association(&state.pool, id, &form.tag).await {
        Ok(_) => Ok(Redirect::to(&format!("/admin/books/{id}")).into_response()),
        Err(error) => render_book_edit_page(&state, &session, id, Some(error_message(error))).await,
    }
}

pub async fn remove_book_tag(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
    Path((book_id, tag_id)): Path<(i64, i64)>,
) -> AppResult<Response> {
    match db::delete_book_tag_association(&state.pool, book_id, tag_id).await {
        Ok(true) => Ok(Redirect::to(&format!("/admin/books/{book_id}")).into_response()),
        Ok(false) => {
            render_book_edit_page(
                &state,
                &session,
                book_id,
                Some("Book-tag association not found".to_string()),
            )
            .await
        }
        Err(error) => {
            render_book_edit_page(&state, &session, book_id, Some(error_message(error))).await
        }
    }
}

pub async fn authors_page(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
) -> AppResult<Response> {
    render_authors_page(&state, &session, None).await
}

pub async fn create_author(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
    Form(form): Form<AuthorForm>,
) -> AppResult<Response> {
    match db::create_author(
        &state.pool,
        crate::models::AuthorPayload {
            id: None,
            name: form.name,
        },
    )
    .await
    {
        Ok(_) => Ok(Redirect::to("/admin/authors").into_response()),
        Err(error) => render_authors_page(&state, &session, Some(error_message(error))).await,
    }
}

pub async fn author_edit_page(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
    Path(id): Path<i64>,
) -> AppResult<Response> {
    render_author_edit_page(&state, &session, id, None).await
}

pub async fn update_author(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
    Path(id): Path<i64>,
    Form(form): Form<AuthorForm>,
) -> AppResult<Response> {
    match db::update_author(
        &state.pool,
        crate::models::AuthorPayload {
            id: Some(id),
            name: form.name,
        },
    )
    .await
    {
        Ok(_) => Ok(Redirect::to(&format!("/admin/authors/{id}")).into_response()),
        Err(error) => {
            render_author_edit_page(&state, &session, id, Some(error_message(error))).await
        }
    }
}

pub async fn delete_author(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<Response> {
    if db::delete_author(&state.pool, id).await? {
        Ok(Redirect::to("/admin/authors").into_response())
    } else {
        Err(AppError::not_found("author not found"))
    }
}

pub async fn admins_page(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
) -> AppResult<Response> {
    render_admins_page(&state, &session, None).await
}

pub async fn create_admin(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
    Form(form): Form<AdminUserForm>,
) -> AppResult<Response> {
    let password_hash = match hash_password(&form.password) {
        Ok(hash) => hash,
        Err(error) => {
            return render_admins_page(&state, &session, Some(error_message(error))).await;
        }
    };

    match db::create_admin(&state.pool, &form.username, &password_hash).await {
        Ok(_) => Ok(Redirect::to("/admin/admins").into_response()),
        Err(error) => render_admins_page(&state, &session, Some(error_message(error))).await,
    }
}

pub async fn admin_edit_page(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
    Path(id): Path<i64>,
) -> AppResult<Response> {
    render_admin_edit_page(&state, &session, id, None).await
}

pub async fn update_admin(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
    Path(id): Path<i64>,
    Form(form): Form<AdminUserForm>,
) -> AppResult<Response> {
    let password_hash = if form.password.trim().is_empty() {
        None
    } else {
        match hash_password(&form.password) {
            Ok(hash) => Some(hash),
            Err(error) => {
                return render_admin_edit_page(&state, &session, id, Some(error_message(error)))
                    .await;
            }
        }
    };

    match db::update_admin(&state.pool, id, &form.username, password_hash.as_deref()).await {
        Ok(_) => Ok(Redirect::to(&format!("/admin/admins/{id}")).into_response()),
        Err(error) => {
            render_admin_edit_page(&state, &session, id, Some(error_message(error))).await
        }
    }
}

pub async fn delete_admin(
    State(state): State<AppState>,
    Extension(session): Extension<AdminSession>,
    Path(id): Path<i64>,
) -> AppResult<Response> {
    if id == session.admin_id {
        return render_admin_edit_page(
            &state,
            &session,
            id,
            Some("You cannot delete the account currently used for this session.".to_string()),
        )
        .await;
    }

    if db::delete_admin(&state.pool, id).await? {
        Ok(Redirect::to("/admin/admins").into_response())
    } else {
        Err(AppError::not_found("admin user not found"))
    }
}

async fn render_books_page(
    state: &AppState,
    session: &AdminSession,
    error: Option<String>,
) -> AppResult<Response> {
    let template = BooksTemplate {
        page_title: "Books",
        current_user: Some(session.username.clone()),
        error,
        books: db::list_books(&state.pool).await?,
    };
    render_template(&template)
}

async fn render_book_edit_page(
    state: &AppState,
    session: &AdminSession,
    id: i64,
    error: Option<String>,
) -> AppResult<Response> {
    let book = db::get_book(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("book not found"))?;
    let all_authors = db::list_authors(&state.pool).await?;
    let associated_author_ids: HashSet<i64> = book.authors.iter().map(|author| author.id).collect();
    let available_authors = all_authors
        .into_iter()
        .filter(|author| !associated_author_ids.contains(&author.id))
        .collect();
    let current_tags = db::get_book_tags(&state.pool, id)
        .await?
        .into_iter()
        .map(|tag| TagView {
            id: tag.id,
            tag: tag.tag,
        })
        .collect();

    let template = BookEditTemplate {
        page_title: "Edit Book",
        current_user: Some(session.username.clone()),
        error,
        book,
        available_authors,
        current_tags,
    };
    render_template(&template)
}

async fn render_authors_page(
    state: &AppState,
    session: &AdminSession,
    error: Option<String>,
) -> AppResult<Response> {
    let template = AuthorsTemplate {
        page_title: "Authors",
        current_user: Some(session.username.clone()),
        error,
        authors: db::list_authors(&state.pool).await?,
    };
    render_template(&template)
}

async fn render_author_edit_page(
    state: &AppState,
    session: &AdminSession,
    id: i64,
    error: Option<String>,
) -> AppResult<Response> {
    let author = db::get_author(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("author not found"))?;
    let books = db::books_by_author(&state.pool, id).await?;
    let template = AuthorEditTemplate {
        page_title: "Edit Author",
        current_user: Some(session.username.clone()),
        error,
        detail: AuthorDetailView { author, books },
    };
    render_template(&template)
}

async fn render_admins_page(
    state: &AppState,
    session: &AdminSession,
    error: Option<String>,
) -> AppResult<Response> {
    let template = AdminsTemplate {
        page_title: "Admin Users",
        current_user: Some(session.username.clone()),
        error,
        admins: db::list_admins(&state.pool).await?,
    };
    render_template(&template)
}

async fn render_admin_edit_page(
    state: &AppState,
    session: &AdminSession,
    id: i64,
    error: Option<String>,
) -> AppResult<Response> {
    let admin = db::get_admin(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("admin user not found"))?;
    let template = AdminEditTemplate {
        page_title: "Edit Admin User",
        current_user: Some(session.username.clone()),
        error,
        detail: AdminDetailView {
            is_current_admin: session.admin_id == id,
            admin,
        },
    };
    render_template(&template)
}

fn render_login(error: Option<String>, username: String) -> AppResult<Response> {
    let template = LoginTemplate {
        page_title: "Admin Login",
        current_user: None,
        error,
        username,
    };
    render_template(&template)
}

fn render_template<T: Template>(template: &T) -> AppResult<Response> {
    Ok(Html(template.render()?).into_response())
}

fn error_message(error: AppError) -> String {
    error.into_status_and_message().1
}
