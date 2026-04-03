//! Askama templates used by the server-side rendered admin interface.

use askama::Template;
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use bookstore_domain::{AdminUser, Author, BookDetails, BookSummary, Tag};
use tracing::error;

pub(crate) struct HtmlTemplate<T>(pub(crate) T);

impl<T> IntoResponse for HtmlTemplate<T>
where
    T: Template,
{
    fn into_response(self) -> Response {
        match self.0.render() {
            Ok(body) => Html(body).into_response(),
            Err(error) => {
                error!(?error, "failed to render template");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "failed to render admin page",
                )
                    .into_response()
            }
        }
    }
}

#[derive(Template)]
#[template(path = "admin/login.html")]
pub(crate) struct LoginTemplate<'a> {
    pub(crate) error: Option<&'a str>,
}

#[derive(Template)]
#[template(path = "admin/change_password.html")]
pub(crate) struct ChangePasswordTemplate<'a> {
    pub(crate) admin: &'a AdminUser,
    pub(crate) error: Option<&'a str>,
}

#[derive(Template)]
#[template(path = "admin/books/list.html")]
pub(crate) struct BooksListTemplate<'a> {
    pub(crate) admin: &'a AdminUser,
    pub(crate) books: &'a [BookSummary],
}

#[derive(Template)]
#[template(path = "admin/books/form.html")]
pub(crate) struct BookFormTemplate<'a> {
    pub(crate) admin: &'a AdminUser,
    pub(crate) error: Option<&'a str>,
    pub(crate) is_new: bool,
    pub(crate) book_id: Option<i64>,
    pub(crate) title: &'a str,
    pub(crate) subtitle: &'a str,
    pub(crate) description: &'a str,
    pub(crate) isbn: &'a str,
    pub(crate) selected_author_ids: &'a [i64],
    pub(crate) tags_text: &'a str,
    pub(crate) authors: &'a [Author],
    pub(crate) tags: &'a [Tag],
}

impl BookFormTemplate<'_> {
    pub(crate) fn author_selected(&self, author_id: &i64) -> bool {
        self.selected_author_ids.contains(author_id)
    }
}

#[derive(Template)]
#[template(path = "admin/authors/list.html")]
pub(crate) struct AuthorsListTemplate<'a> {
    pub(crate) admin: &'a AdminUser,
    pub(crate) authors: &'a [Author],
    pub(crate) error: Option<&'a str>,
    pub(crate) create_name: &'a str,
}

#[derive(Template)]
#[template(path = "admin/authors/form.html")]
pub(crate) struct AuthorFormTemplate<'a> {
    pub(crate) admin: &'a AdminUser,
    pub(crate) author_id: i64,
    pub(crate) name: &'a str,
    pub(crate) error: Option<&'a str>,
}

#[derive(Template)]
#[template(path = "admin/admins/list.html")]
pub(crate) struct AdminsListTemplate<'a> {
    pub(crate) admin: &'a AdminUser,
    pub(crate) admins: &'a [AdminUser],
    pub(crate) error: Option<&'a str>,
    pub(crate) create_username: &'a str,
}

#[derive(Template)]
#[template(path = "admin/admins/form.html")]
pub(crate) struct AdminFormTemplate<'a> {
    pub(crate) admin: &'a AdminUser,
    pub(crate) target_admin: &'a AdminUser,
    pub(crate) error: Option<&'a str>,
    pub(crate) username: &'a str,
}

pub(crate) fn book_form_from_book<'a>(
    admin: &'a AdminUser,
    book: &'a BookDetails,
    authors: &'a [Author],
    tags: &'a [Tag],
    error: Option<&'a str>,
    tags_text: &'a str,
    selected_author_ids: &'a [i64],
) -> BookFormTemplate<'a> {
    BookFormTemplate {
        admin,
        error,
        is_new: false,
        book_id: Some(book.id),
        title: &book.title,
        subtitle: book.subtitle.as_deref().unwrap_or_default(),
        description: &book.description,
        isbn: &book.isbn,
        selected_author_ids,
        tags_text,
        authors,
        tags,
    }
}
