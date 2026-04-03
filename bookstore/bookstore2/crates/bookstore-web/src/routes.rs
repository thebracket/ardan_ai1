//! Axum route definitions for the bookstore API and admin interface.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::{
    Form, Json, Router,
    extract::{Extension, Path, Request, State},
    http::{HeaderMap, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::{delete, get, post},
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use bookstore_application::{ApplicationError, BookstoreService};
use bookstore_domain::{
    AdminLogin, AdminPasswordChange, AdminUser, BookAuthorLink, BookTagLink, CatalogRepository,
    CreateAdmin, PasswordManager, UpdateAdmin,
};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use tracing::{error, info, instrument, warn};
use uuid::Uuid;

use crate::{
    dto::{
        AuthorDto, BookAuthorLinkDto, BookDetailsDto, BookSummaryDto, BookTagLinkDto,
        CreateAuthorDto, CreateBookDto, TagDto, UpdateAuthorDto, UpdateBookDto,
    },
    error::WebError,
    templates::{
        AdminFormTemplate, AdminsListTemplate, AuthorFormTemplate, AuthorsListTemplate,
        BookFormTemplate, BooksListTemplate, ChangePasswordTemplate, HtmlTemplate, LoginTemplate,
        book_form_from_book,
    },
};

/// Configures the web delivery layer.
#[derive(Debug, Clone)]
pub struct WebConfig {
    /// The HMAC secret used to sign admin JWTs.
    pub jwt_secret: String,
    /// The cookie name used to store the admin JWT.
    pub admin_cookie_name: String,
    /// The session lifetime, in seconds.
    pub jwt_ttl_seconds: u64,
    /// Whether cookies should be marked `Secure`.
    pub secure_cookies: bool,
}

/// Builds the complete Axum router for the JSON API and admin interface.
///
/// This function wires middleware, routes, and shared application state without performing I/O.
pub fn build_router<R, P>(service: BookstoreService<R, P>, config: WebConfig) -> Router
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let state = AppState {
        service,
        jwt: JwtCodec::new(
            config.jwt_secret.clone(),
            config.admin_cookie_name.clone(),
            config.jwt_ttl_seconds,
            config.secure_cookies,
        ),
    };

    let api_router = Router::new()
        .route("/books", get(api_list_books).post(api_create_book).put(api_update_book))
        .route("/books/{id}", get(api_get_book).delete(api_delete_book))
        .route("/authors", get(api_list_authors).post(api_create_author).put(api_update_author))
        .route("/authors/{id}", get(api_get_author).delete(api_delete_author))
        .route("/books_by_author/{author_id}", get(api_books_by_author))
        .route("/books_by_author", post(api_add_book_author))
        .route(
            "/books_by_author/{author_id}/{book_id}",
            delete(api_remove_book_author),
        )
        .route("/books_by_tag/{tag}", get(api_books_by_tag))
        .route("/books_by_tag", post(api_add_book_tag))
        .route("/books_by_tag/{book_id}/{tag_id}", delete(api_remove_book_tag))
        .layer(middleware::from_fn_with_state(state.clone(), require_api_key));

    let admin_authenticated = Router::new()
        .route("/", get(admin_root))
        .route("/logout", post(admin_logout))
        .route("/change-password", get(admin_change_password_form).post(admin_change_password))
        .route("/books", get(admin_books))
        .route("/books/new", get(admin_book_new).post(admin_book_create))
        .route("/books/{id}", get(admin_book_edit).post(admin_book_update))
        .route("/books/{id}/delete", post(admin_book_delete))
        .route("/authors", get(admin_authors).post(admin_author_create))
        .route("/authors/{id}", get(admin_author_edit).post(admin_author_update))
        .route("/authors/{id}/delete", post(admin_author_delete))
        .route("/admins", get(admin_admins).post(admin_admin_create))
        .route("/admins/{id}", get(admin_admin_edit).post(admin_admin_update))
        .route("/admins/{id}/delete", post(admin_admin_delete))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            require_admin_session,
        ));

    let admin_public = Router::new()
        .route("/", get(root_redirect))
        .route("/admin/login", get(admin_login_form).post(admin_login))
        .nest("/admin", admin_authenticated);

    Router::new()
        .merge(api_router)
        .merge(admin_public)
        .with_state(state)
}

#[derive(Clone)]
struct AppState<R, P> {
    service: BookstoreService<R, P>,
    jwt: JwtCodec,
}

#[derive(Debug, Clone)]
struct JwtCodec {
    secret: Vec<u8>,
    cookie_name: String,
    ttl_seconds: u64,
    secure_cookies: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AdminClaims {
    sub: i64,
    exp: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JwtHeader {
    alg: String,
    typ: String,
}

#[derive(Debug, Deserialize)]
struct AdminLoginForm {
    username: String,
    password: String,
}

#[derive(Debug, Deserialize)]
struct ChangePasswordForm {
    current_password: String,
    new_password: String,
}

#[derive(Debug, Deserialize)]
struct AuthorFormData {
    name: String,
}

#[derive(Debug, Deserialize)]
struct AdminFormData {
    username: String,
    password: String,
}

#[derive(Debug, Deserialize)]
struct BookFormData {
    title: String,
    subtitle: String,
    description: String,
    isbn: String,
    #[serde(default)]
    author_ids: Vec<i64>,
    tags: String,
}

impl JwtCodec {
    fn new(secret: String, cookie_name: String, ttl_seconds: u64, secure_cookies: bool) -> Self {
        Self {
            secret: secret.into_bytes(),
            cookie_name,
            ttl_seconds,
            secure_cookies,
        }
    }

    fn create_token(&self, admin_id: i64) -> Result<String, String> {
        let expiration = SystemTime::now()
            .checked_add(Duration::from_secs(self.ttl_seconds))
            .unwrap_or(SystemTime::now())
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as usize;
        let header = JwtHeader {
            alg: "HS256".to_owned(),
            typ: "JWT".to_owned(),
        };
        let claims = AdminClaims {
            sub: admin_id,
            exp: expiration,
        };
        let header_json = serde_json::to_vec(&header).map_err(|error| error.to_string())?;
        let claims_json = serde_json::to_vec(&claims).map_err(|error| error.to_string())?;
        let header_segment = URL_SAFE_NO_PAD.encode(header_json);
        let claims_segment = URL_SAFE_NO_PAD.encode(claims_json);
        let signing_input = format!("{header_segment}.{claims_segment}");
        let signature = self.sign(&signing_input)?;
        Ok(format!(
            "{signing_input}.{}",
            URL_SAFE_NO_PAD.encode(signature)
        ))
    }

    fn decode_token(&self, token: &str) -> Result<AdminClaims, String> {
        let mut segments = token.split('.');
        let Some(header_segment) = segments.next() else {
            return Err("missing header segment".to_owned());
        };
        let Some(claims_segment) = segments.next() else {
            return Err("missing claims segment".to_owned());
        };
        let Some(signature_segment) = segments.next() else {
            return Err("missing signature segment".to_owned());
        };
        if segments.next().is_some() {
            return Err("too many JWT segments".to_owned());
        }

        let signing_input = format!("{header_segment}.{claims_segment}");
        let signature = URL_SAFE_NO_PAD
            .decode(signature_segment)
            .map_err(|error| error.to_string())?;
        let mut mac =
            Hmac::<Sha256>::new_from_slice(&self.secret).map_err(|error| error.to_string())?;
        mac.update(signing_input.as_bytes());
        mac.verify_slice(&signature)
            .map_err(|_| "invalid JWT signature".to_owned())?;

        let header_bytes = URL_SAFE_NO_PAD
            .decode(header_segment)
            .map_err(|error| error.to_string())?;
        let header: JwtHeader =
            serde_json::from_slice(&header_bytes).map_err(|error| error.to_string())?;
        if header.alg != "HS256" || header.typ != "JWT" {
            return Err("unexpected JWT header".to_owned());
        }

        let claims_bytes = URL_SAFE_NO_PAD
            .decode(claims_segment)
            .map_err(|error| error.to_string())?;
        let claims: AdminClaims =
            serde_json::from_slice(&claims_bytes).map_err(|error| error.to_string())?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as usize;
        if claims.exp < now {
            return Err("JWT has expired".to_owned());
        }
        Ok(claims)
    }

    fn build_cookie(&self, token: String) -> Cookie<'static> {
        Cookie::build((self.cookie_name.clone(), token))
            .http_only(true)
            .path("/")
            .same_site(SameSite::Lax)
            .secure(self.secure_cookies)
            .build()
    }

    fn remove_cookie(&self) -> Cookie<'static> {
        let mut cookie = Cookie::build((self.cookie_name.clone(), String::new()))
            .http_only(true)
            .path("/")
            .same_site(SameSite::Lax)
            .secure(self.secure_cookies)
            .build();
        cookie.make_removal();
        cookie
    }

    fn sign(&self, message: &str) -> Result<Vec<u8>, String> {
        let mut mac =
            Hmac::<Sha256>::new_from_slice(&self.secret).map_err(|error| error.to_string())?;
        mac.update(message.as_bytes());
        Ok(mac.finalize().into_bytes().to_vec())
    }
}

#[instrument(skip(state, headers, request, next))]
async fn require_api_key<R, P>(
    State(state): State<AppState<R, P>>,
    headers: HeaderMap,
    request: Request,
    next: Next,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let Some(raw_header) = headers.get(header::AUTHORIZATION) else {
        return WebError(ApplicationError::Unauthorized).into_response();
    };
    let Ok(raw_header) = raw_header.to_str() else {
        return WebError(ApplicationError::Unauthorized).into_response();
    };
    let token = raw_header
        .strip_prefix("Bearer ")
        .or_else(|| raw_header.strip_prefix("Bearer: "));
    let Some(token) = token else {
        return WebError(ApplicationError::Unauthorized).into_response();
    };
    let Ok(key) = Uuid::parse_str(token.trim()) else {
        return WebError(ApplicationError::Unauthorized).into_response();
    };
    if let Err(error) = state.service.authorize_api_key(key).await {
        return WebError(error).into_response();
    }
    next.run(request).await
}

#[instrument(skip(state, jar, request, next))]
async fn require_admin_session<R, P>(
    State(state): State<AppState<R, P>>,
    jar: CookieJar,
    mut request: Request,
    next: Next,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let Some(cookie) = jar.get(&state.jwt.cookie_name) else {
        return Redirect::to("/admin/login").into_response();
    };
    let claims = match state.jwt.decode_token(cookie.value()) {
        Ok(claims) => claims,
        Err(error) => {
            warn!(?error, "failed to decode admin session");
            return Redirect::to("/admin/login").into_response();
        }
    };
    let admin = match state.service.get_admin(claims.sub).await {
        Ok(admin) => admin,
        Err(error) => {
            warn!(?error, admin_id = claims.sub, "failed to load admin from session");
            return Redirect::to("/admin/login").into_response();
        }
    };
    request.extensions_mut().insert(admin);
    next.run(request).await
}

async fn api_list_books<R, P>(
    State(state): State<AppState<R, P>>,
) -> Result<Json<Vec<BookSummaryDto>>, WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let books = state.service.list_books().await?;
    Ok(Json(books.into_iter().map(BookSummaryDto::from).collect()))
}

async fn api_get_book<R, P>(
    State(state): State<AppState<R, P>>,
    Path(id): Path<i64>,
) -> Result<Json<BookDetailsDto>, WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let book = state.service.get_book(id).await?;
    Ok(Json(BookDetailsDto::from(book)))
}

async fn api_create_book<R, P>(
    State(state): State<AppState<R, P>>,
    Json(payload): Json<CreateBookDto>,
) -> Result<(StatusCode, Json<BookDetailsDto>), WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let book = state.service.create_book(payload.into()).await?;
    Ok((StatusCode::CREATED, Json(BookDetailsDto::from(book))))
}

async fn api_update_book<R, P>(
    State(state): State<AppState<R, P>>,
    Json(payload): Json<UpdateBookDto>,
) -> Result<Json<BookDetailsDto>, WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let book = state.service.update_book(payload.into()).await?;
    Ok(Json(BookDetailsDto::from(book)))
}

async fn api_delete_book<R, P>(
    State(state): State<AppState<R, P>>,
    Path(id): Path<i64>,
) -> Result<StatusCode, WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    state.service.delete_book(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn api_list_authors<R, P>(
    State(state): State<AppState<R, P>>,
) -> Result<Json<Vec<AuthorDto>>, WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let authors = state.service.list_authors().await?;
    Ok(Json(authors.into_iter().map(AuthorDto::from).collect()))
}

async fn api_get_author<R, P>(
    State(state): State<AppState<R, P>>,
    Path(id): Path<i64>,
) -> Result<Json<AuthorDto>, WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let author = state.service.get_author(id).await?;
    Ok(Json(AuthorDto::from(author)))
}

async fn api_create_author<R, P>(
    State(state): State<AppState<R, P>>,
    Json(payload): Json<CreateAuthorDto>,
) -> Result<(StatusCode, Json<AuthorDto>), WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let author = state.service.create_author(payload.into()).await?;
    Ok((StatusCode::CREATED, Json(AuthorDto::from(author))))
}

async fn api_update_author<R, P>(
    State(state): State<AppState<R, P>>,
    Json(payload): Json<UpdateAuthorDto>,
) -> Result<Json<AuthorDto>, WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let author = state.service.update_author(payload.into()).await?;
    Ok(Json(AuthorDto::from(author)))
}

async fn api_delete_author<R, P>(
    State(state): State<AppState<R, P>>,
    Path(id): Path<i64>,
) -> Result<StatusCode, WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    state.service.delete_author(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn api_books_by_author<R, P>(
    State(state): State<AppState<R, P>>,
    Path(author_id): Path<i64>,
) -> Result<Json<Vec<BookSummaryDto>>, WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let books = state.service.list_books_by_author(author_id).await?;
    Ok(Json(books.into_iter().map(BookSummaryDto::from).collect()))
}

async fn api_add_book_author<R, P>(
    State(state): State<AppState<R, P>>,
    Json(payload): Json<BookAuthorLinkDto>,
) -> Result<StatusCode, WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    state
        .service
        .add_book_author(BookAuthorLink {
            book_id: payload.book_id,
            author_id: payload.author_id,
        })
        .await?;
    Ok(StatusCode::CREATED)
}

async fn api_remove_book_author<R, P>(
    State(state): State<AppState<R, P>>,
    Path((author_id, book_id)): Path<(i64, i64)>,
) -> Result<StatusCode, WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    state.service.remove_book_author(author_id, book_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn api_books_by_tag<R, P>(
    State(state): State<AppState<R, P>>,
    Path(tag): Path<String>,
) -> Result<Json<Vec<BookSummaryDto>>, WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let books = state.service.list_books_by_tag(tag).await?;
    Ok(Json(books.into_iter().map(BookSummaryDto::from).collect()))
}

async fn api_add_book_tag<R, P>(
    State(state): State<AppState<R, P>>,
    Json(payload): Json<BookTagLinkDto>,
) -> Result<(StatusCode, Json<TagDto>), WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let tag = state
        .service
        .add_book_tag(BookTagLink {
            book_id: payload.book_id,
            tag: payload.tag,
        })
        .await?;
    Ok((StatusCode::CREATED, Json(TagDto::from(tag))))
}

async fn api_remove_book_tag<R, P>(
    State(state): State<AppState<R, P>>,
    Path((book_id, tag_id)): Path<(i64, i64)>,
) -> Result<StatusCode, WebError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    state.service.remove_book_tag(book_id, tag_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn root_redirect() -> Redirect {
    Redirect::to("/admin")
}

async fn admin_login_form() -> impl IntoResponse {
    HtmlTemplate(LoginTemplate { error: None })
}

async fn admin_login<R, P>(
    State(state): State<AppState<R, P>>,
    jar: CookieJar,
    Form(form): Form<AdminLoginForm>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let login = AdminLogin {
        username: form.username,
        password: form.password,
    };
    let admin = match state.service.authenticate_admin(login).await {
        Ok(admin) => admin,
        Err(ApplicationError::AuthenticationFailed) | Err(ApplicationError::Unauthorized) => {
            return HtmlTemplate(LoginTemplate {
                error: Some("Invalid username or password."),
            })
            .into_response();
        }
        Err(error) => {
            error!(?error, "failed to authenticate admin");
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                "Unable to log in right now.",
            )
                .into_response();
        }
    };

    let token = match state.jwt.create_token(admin.id) {
        Ok(token) => token,
        Err(error) => {
            error!(?error, admin_id = admin.id, "failed to create admin session token");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Unable to create a session.",
            )
                .into_response();
        }
    };

    let redirect_target = if admin.must_change_password {
        "/admin/change-password"
    } else {
        "/admin/books"
    };
    info!(admin_id = admin.id, "admin logged in");
    (
        jar.add(state.jwt.build_cookie(token)),
        Redirect::to(redirect_target),
    )
        .into_response()
}

async fn admin_logout<R, P>(State(state): State<AppState<R, P>>, jar: CookieJar) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    (jar.remove(state.jwt.remove_cookie()), Redirect::to("/admin/login")).into_response()
}

async fn admin_root(Extension(admin): Extension<AdminUser>) -> Response {
    if admin.must_change_password {
        return Redirect::to("/admin/change-password").into_response();
    }
    Redirect::to("/admin/books").into_response()
}

async fn admin_change_password_form(Extension(admin): Extension<AdminUser>) -> Response {
    HtmlTemplate(ChangePasswordTemplate {
        admin: &admin,
        error: None,
    })
    .into_response()
}

async fn admin_change_password<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
    jar: CookieJar,
    Form(form): Form<ChangePasswordForm>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let result = state
        .service
        .change_admin_password(AdminPasswordChange {
            admin_id: admin.id,
            current_password: form.current_password,
            new_password: form.new_password,
        })
        .await;

    let admin = match result {
        Ok(admin) => admin,
        Err(ApplicationError::AuthenticationFailed) => {
            return HtmlTemplate(ChangePasswordTemplate {
                admin: &admin,
                error: Some("The current password is incorrect."),
            })
            .into_response();
        }
        Err(error) => {
            let message = admin_message(&error);
            return HtmlTemplate(ChangePasswordTemplate {
                admin: &admin,
                error: Some(message),
            })
            .into_response();
        }
    };

    let token = match state.jwt.create_token(admin.id) {
        Ok(token) => token,
        Err(error) => {
            error!(?error, admin_id = admin.id, "failed to create refreshed admin session token");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Unable to update the session.",
            )
                .into_response();
        }
    };

    (
        jar.add(state.jwt.build_cookie(token)),
        Redirect::to("/admin/books"),
    )
        .into_response()
}

async fn admin_books<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    match state.service.list_books().await {
        Ok(books) => HtmlTemplate(BooksListTemplate {
            admin: &admin,
            books: &books,
        })
        .into_response(),
        Err(error) => admin_service_error_response(error),
    }
}

async fn admin_book_new<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    match load_book_form_data(&state, &admin).await {
        Ok((authors, tags)) => HtmlTemplate(BookFormTemplate {
            admin: &admin,
            error: None,
            is_new: true,
            book_id: None,
            title: "",
            subtitle: "",
            description: "",
            isbn: "",
            selected_author_ids: &[],
            tags_text: "",
            authors: &authors,
            tags: &tags,
        })
        .into_response(),
        Err(error) => admin_service_error_response(error),
    }
}

async fn admin_book_create<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
    Form(form): Form<BookFormData>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    let create_input = CreateBookDto {
        title: form.title.clone(),
        subtitle: optional_string(form.subtitle.clone()),
        description: form.description.clone(),
        isbn: form.isbn.clone(),
        author_ids: form.author_ids.clone(),
        tags: split_tags(&form.tags),
    };
    match state.service.create_book(create_input.into()).await {
        Ok(_) => Redirect::to("/admin/books").into_response(),
        Err(error) => match load_book_form_data(&state, &admin).await {
            Ok((authors, tags)) => HtmlTemplate(BookFormTemplate {
                admin: &admin,
                error: Some(admin_message(&error)),
                is_new: true,
                book_id: None,
                title: &form.title,
                subtitle: &form.subtitle,
                description: &form.description,
                isbn: &form.isbn,
                selected_author_ids: &form.author_ids,
                tags_text: &form.tags,
                authors: &authors,
                tags: &tags,
            })
            .into_response(),
            Err(load_error) => admin_service_error_response(load_error),
        },
    }
}

async fn admin_book_edit<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
    Path(id): Path<i64>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    let book = match state.service.get_book(id).await {
        Ok(book) => book,
        Err(error) => return admin_service_error_response(error),
    };
    let (authors, tags) = match load_book_form_data(&state, &admin).await {
        Ok(data) => data,
        Err(error) => return admin_service_error_response(error),
    };
    let selected_author_ids: Vec<i64> = book.authors.iter().map(|author| author.id).collect();
    let tags_text = join_tags(&book.tags);
    HtmlTemplate(book_form_from_book(
        &admin,
        &book,
        &authors,
        &tags,
        None,
        &tags_text,
        &selected_author_ids,
    ))
    .into_response()
}

async fn admin_book_update<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
    Path(id): Path<i64>,
    Form(form): Form<BookFormData>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    let update_input = UpdateBookDto {
        id,
        title: form.title.clone(),
        subtitle: optional_string(form.subtitle.clone()),
        description: form.description.clone(),
        isbn: form.isbn.clone(),
        author_ids: form.author_ids.clone(),
        tags: split_tags(&form.tags),
    };
    match state.service.update_book(update_input.into()).await {
        Ok(_) => Redirect::to("/admin/books").into_response(),
        Err(error) => match load_book_form_data(&state, &admin).await {
            Ok((authors, tags)) => HtmlTemplate(BookFormTemplate {
                admin: &admin,
                error: Some(admin_message(&error)),
                is_new: false,
                book_id: Some(id),
                title: &form.title,
                subtitle: &form.subtitle,
                description: &form.description,
                isbn: &form.isbn,
                selected_author_ids: &form.author_ids,
                tags_text: &form.tags,
                authors: &authors,
                tags: &tags,
            })
            .into_response(),
            Err(load_error) => admin_service_error_response(load_error),
        },
    }
}

async fn admin_book_delete<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
    Path(id): Path<i64>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    match state.service.delete_book(id).await {
        Ok(()) => Redirect::to("/admin/books").into_response(),
        Err(error) => admin_service_error_response(error),
    }
}

async fn admin_authors<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    match state.service.list_authors().await {
        Ok(authors) => HtmlTemplate(AuthorsListTemplate {
            admin: &admin,
            authors: &authors,
            error: None,
            create_name: "",
        })
        .into_response(),
        Err(error) => admin_service_error_response(error),
    }
}

async fn admin_author_create<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
    Form(form): Form<AuthorFormData>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    match state
        .service
        .create_author(CreateAuthorDto {
            name: form.name.clone(),
        }
        .into())
        .await
    {
        Ok(_) => Redirect::to("/admin/authors").into_response(),
        Err(error) => match state.service.list_authors().await {
            Ok(authors) => HtmlTemplate(AuthorsListTemplate {
                admin: &admin,
                authors: &authors,
                error: Some(admin_message(&error)),
                create_name: &form.name,
            })
            .into_response(),
            Err(load_error) => admin_service_error_response(load_error),
        },
    }
}

async fn admin_author_edit<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
    Path(id): Path<i64>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    match state.service.get_author(id).await {
        Ok(author) => HtmlTemplate(AuthorFormTemplate {
            admin: &admin,
            author_id: author.id,
            name: &author.name,
            error: None,
        })
        .into_response(),
        Err(error) => admin_service_error_response(error),
    }
}

async fn admin_author_update<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
    Path(id): Path<i64>,
    Form(form): Form<AuthorFormData>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    match state
        .service
        .update_author(UpdateAuthorDto {
            id,
            name: form.name.clone(),
        }
        .into())
        .await
    {
        Ok(_) => Redirect::to("/admin/authors").into_response(),
        Err(error) => HtmlTemplate(AuthorFormTemplate {
            admin: &admin,
            author_id: id,
            name: &form.name,
            error: Some(admin_message(&error)),
        })
        .into_response(),
    }
}

async fn admin_author_delete<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
    Path(id): Path<i64>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    match state.service.delete_author(id).await {
        Ok(()) => Redirect::to("/admin/authors").into_response(),
        Err(error) => admin_service_error_response(error),
    }
}

async fn admin_admins<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    match state.service.list_admins().await {
        Ok(admins) => HtmlTemplate(AdminsListTemplate {
            admin: &admin,
            admins: &admins,
            error: None,
            create_username: "",
        })
        .into_response(),
        Err(error) => admin_service_error_response(error),
    }
}

async fn admin_admin_create<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
    Form(form): Form<AdminFormData>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    match state
        .service
        .create_admin(CreateAdmin {
            username: form.username.clone(),
            password: form.password.clone(),
        })
        .await
    {
        Ok(_) => Redirect::to("/admin/admins").into_response(),
        Err(error) => match state.service.list_admins().await {
            Ok(admins) => HtmlTemplate(AdminsListTemplate {
                admin: &admin,
                admins: &admins,
                error: Some(admin_message(&error)),
                create_username: &form.username,
            })
            .into_response(),
            Err(load_error) => admin_service_error_response(load_error),
        },
    }
}

async fn admin_admin_edit<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
    Path(id): Path<i64>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    match state.service.get_admin(id).await {
        Ok(target_admin) => HtmlTemplate(AdminFormTemplate {
            admin: &admin,
            target_admin: &target_admin,
            error: None,
            username: &target_admin.username,
        })
        .into_response(),
        Err(error) => admin_service_error_response(error),
    }
}

async fn admin_admin_update<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
    Path(id): Path<i64>,
    Form(form): Form<AdminFormData>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    match state
        .service
        .update_admin(UpdateAdmin {
            id,
            username: form.username.clone(),
            password: optional_string(form.password.clone()),
        })
        .await
    {
        Ok(_) => Redirect::to("/admin/admins").into_response(),
        Err(error) => {
            let target_admin = AdminUser {
                id,
                username: form.username.clone(),
                must_change_password: false,
            };
            HtmlTemplate(AdminFormTemplate {
                admin: &admin,
                target_admin: &target_admin,
                error: Some(admin_message(&error)),
                username: &form.username,
            })
            .into_response()
        }
    }
}

async fn admin_admin_delete<R, P>(
    State(state): State<AppState<R, P>>,
    Extension(admin): Extension<AdminUser>,
    Path(id): Path<i64>,
) -> Response
where
    R: CatalogRepository,
    P: PasswordManager,
{
    if let Some(response) = must_change_password_redirect(&admin) {
        return response;
    }
    match state.service.delete_admin(admin.id, id).await {
        Ok(()) => Redirect::to("/admin/admins").into_response(),
        Err(error) => match state.service.list_admins().await {
            Ok(admins) => HtmlTemplate(AdminsListTemplate {
                admin: &admin,
                admins: &admins,
                error: Some(admin_message(&error)),
                create_username: "",
            })
            .into_response(),
            Err(load_error) => admin_service_error_response(load_error),
        },
    }
}

async fn load_book_form_data<R, P>(
    state: &AppState<R, P>,
    admin: &AdminUser,
) -> Result<(Vec<bookstore_domain::Author>, Vec<bookstore_domain::Tag>), ApplicationError>
where
    R: CatalogRepository,
    P: PasswordManager,
{
    let _ = admin;
    let authors = state.service.list_authors().await?;
    let tags = state.service.list_tags().await?;
    Ok((authors, tags))
}

fn admin_message(error: &ApplicationError) -> &'static str {
    match error {
        ApplicationError::Validation(_) => "Please correct the submitted values.",
        ApplicationError::Unauthorized => "You are not authorized to perform that action.",
        ApplicationError::AuthenticationFailed => "The supplied credentials were invalid.",
        ApplicationError::Forbidden(message) => message,
        ApplicationError::NotFound(_) => "The requested record could not be found.",
        ApplicationError::Conflict(_) => "That value is already in use.",
        ApplicationError::Unavailable => "The service is temporarily unavailable.",
    }
}

fn admin_service_error_response(error: ApplicationError) -> Response {
    let status = match error {
        ApplicationError::Validation(_) => StatusCode::BAD_REQUEST,
        ApplicationError::Unauthorized => StatusCode::UNAUTHORIZED,
        ApplicationError::AuthenticationFailed => StatusCode::UNAUTHORIZED,
        ApplicationError::Forbidden(_) => StatusCode::FORBIDDEN,
        ApplicationError::NotFound(_) => StatusCode::NOT_FOUND,
        ApplicationError::Conflict(_) => StatusCode::CONFLICT,
        ApplicationError::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
    };
    (status, admin_message(&error)).into_response()
}

fn must_change_password_redirect(admin: &AdminUser) -> Option<Response> {
    if admin.must_change_password {
        Some(Redirect::to("/admin/change-password").into_response())
    } else {
        None
    }
}

fn split_tags(tags: &str) -> Vec<String> {
    tags.split(',')
        .filter_map(|tag| {
            let trimmed = tag.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_owned())
            }
        })
        .collect()
}

fn join_tags(tags: &[bookstore_domain::Tag]) -> String {
    tags.iter()
        .map(|tag| tag.tag.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn optional_string(value: String) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}
