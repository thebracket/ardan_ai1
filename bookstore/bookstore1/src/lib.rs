pub mod admin;
pub mod api;
pub mod auth;
pub mod config;
pub mod db;
pub mod error;
pub mod models;
pub mod state;

use axum::{
    Router, middleware,
    response::Redirect,
    routing::{delete, get, post},
};
use state::AppState;
use tower_http::trace::TraceLayer;

use crate::{config::Config, error::AppResult};

pub async fn build_app(config: Config) -> AppResult<Router> {
    let pool = db::init_pool(&config.database_url).await?;
    db::run_migrations(&pool).await?;
    Ok(app_router(AppState::new(pool, config)))
}

pub fn app_router(state: AppState) -> Router {
    let api_state = state.clone();
    let admin_state = state.clone();

    let api_router = Router::new()
        .route(
            "/books",
            get(api::list_books)
                .post(api::create_book)
                .put(api::update_book),
        )
        .route("/books/{id}", get(api::get_book).delete(api::delete_book))
        .route(
            "/authors",
            get(api::list_authors)
                .post(api::create_author)
                .put(api::update_author),
        )
        .route(
            "/authors/{id}",
            get(api::get_author).delete(api::delete_author),
        )
        .route("/books_by_author/{author_id}", get(api::books_by_author))
        .route(
            "/books_by_author",
            post(api::create_book_author_association),
        )
        .route(
            "/books_by_author/{author_id}/{book_id}",
            delete(api::delete_book_author_association),
        )
        .route("/books_by_tag/{tag}", get(api::books_by_tag))
        .route("/books_by_tag", post(api::create_book_tag_association))
        .route(
            "/books_by_tag/{book_id}/{tag_id}",
            delete(api::delete_book_tag_association),
        )
        .route_layer(middleware::from_fn_with_state(
            api_state,
            auth::require_api_key,
        ));

    let admin_public = Router::new()
        .route("/login", get(admin::login_page).post(admin::login))
        .route("/logout", post(admin::logout));

    let admin_protected = Router::new()
        .route("/", get(admin::admin_root))
        .route("/books", get(admin::books_page).post(admin::create_book))
        .route("/books/{id}", get(admin::book_edit_page))
        .route("/books/{id}/update", post(admin::update_book))
        .route("/books/{id}/delete", post(admin::delete_book))
        .route("/books/{id}/authors", post(admin::add_book_author))
        .route(
            "/books/{book_id}/authors/{author_id}/delete",
            post(admin::remove_book_author),
        )
        .route("/books/{id}/tags", post(admin::add_book_tag))
        .route(
            "/books/{book_id}/tags/{tag_id}/delete",
            post(admin::remove_book_tag),
        )
        .route(
            "/authors",
            get(admin::authors_page).post(admin::create_author),
        )
        .route("/authors/{id}", get(admin::author_edit_page))
        .route("/authors/{id}/update", post(admin::update_author))
        .route("/authors/{id}/delete", post(admin::delete_author))
        .route("/admins", get(admin::admins_page).post(admin::create_admin))
        .route("/admins/{id}", get(admin::admin_edit_page))
        .route("/admins/{id}/update", post(admin::update_admin))
        .route("/admins/{id}/delete", post(admin::delete_admin))
        .route_layer(middleware::from_fn_with_state(
            admin_state,
            auth::require_admin,
        ));

    Router::new()
        .route("/", get(root))
        .merge(api_router)
        .nest("/admin", admin_public.merge(admin_protected))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn root() -> Redirect {
    Redirect::to("/admin")
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
    };
    use serde_json::{Value, json};
    use tower::ServiceExt;
    use uuid::Uuid;

    use crate::{config::Config, db, state::AppState};

    async fn test_app() -> axum::Router {
        let database_url = format!("sqlite:///tmp/bookstore-test-{}.db", Uuid::new_v4());
        let config = Config {
            bind_addr: "127.0.0.1:0".parse().unwrap(),
            database_url,
            jwt_secret: "test-secret".to_string(),
            secure_cookies: false,
        };
        let pool = db::init_pool(&config.database_url).await.unwrap();
        db::run_migrations(&pool).await.unwrap();
        super::app_router(AppState {
            pool,
            config: Arc::new(config),
        })
    }

    async fn json_body(response: axum::response::Response) -> Value {
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn seeded_api_key_allows_book_listing() {
        let app = test_app().await;
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/books")
                    .header(
                        header::AUTHORIZATION,
                        "Bearer 11111111-1111-1111-1111-111111111111",
                    )
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(json_body(response).await, json!([]));
    }

    #[tokio::test]
    async fn api_rejects_missing_bearer_token() {
        let app = test_app().await;
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/books")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn books_crud_round_trip_with_relations() {
        let app = test_app().await;
        let token = "Bearer 11111111-1111-1111-1111-111111111111";

        let create_author = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/authors")
                    .header(header::AUTHORIZATION, token)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"name":"Terry Pratchett"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(create_author.status(), StatusCode::CREATED);
        let author_id = json_body(create_author).await["id"].as_i64().unwrap();

        let create_book = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/books")
                    .header(header::AUTHORIZATION, token)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(format!(
                        r#"{{"title":"Guards! Guards!","sub_title":"City Watch","description":"A Discworld novel","isbn":"9780061020643","author_ids":[{author_id}],"tags":["Fantasy","satire"]}}"#
                    )))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(create_book.status(), StatusCode::CREATED);
        let created_book = json_body(create_book).await;
        let book_id = created_book["id"].as_i64().unwrap();
        assert_eq!(created_book["authors"][0]["name"], "Terry Pratchett");
        assert_eq!(created_book["tags"], json!(["fantasy", "satire"]));

        let fetched = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/books/{book_id}"))
                    .header(header::AUTHORIZATION, token)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(fetched.status(), StatusCode::OK);

        let deleted = app
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(format!("/books/{book_id}"))
                    .header(header::AUTHORIZATION, token)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(deleted.status(), StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn admin_login_sets_cookie_and_reaches_books_page() {
        let app = test_app().await;

        let login = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/admin/login")
                    .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                    .body(Body::from("username=test&password=test"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(login.status(), StatusCode::SEE_OTHER);

        let cookie = login
            .headers()
            .get(header::SET_COOKIE)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();

        let books_page = app
            .oneshot(
                Request::builder()
                    .uri("/admin/books")
                    .header(header::COOKIE, cookie)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(books_page.status(), StatusCode::OK);
        let body = String::from_utf8(
            to_bytes(books_page.into_body(), usize::MAX)
                .await
                .unwrap()
                .to_vec(),
        )
        .unwrap();
        assert!(body.contains("Books"));
    }
}
