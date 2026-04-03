use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use bookstore_application::BookstoreService;
use bookstore_domain::CreateAdmin;
use bookstore_infra_sqlite::{ArgonPasswordManager, SqliteRepository};
use bookstore_server::{Config, connect_pool, migrate, router_from_pool};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

fn test_config(database_url: String) -> Config {
    Config {
        bind_address: "127.0.0.1:0".to_owned(),
        database_url,
        database_max_connections: 5,
        jwt_secret: "integration-secret".to_owned(),
        admin_cookie_name: "bookstore_admin".to_owned(),
        jwt_ttl_seconds: 3600,
        secure_cookies: false,
        otel_exporter_otlp_endpoint: None,
        otel_service_name: "bookstore-test".to_owned(),
    }
}

async fn test_router(test_name: &str) -> (Router, sqlx::SqlitePool) {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let database_path = temp_dir.path().join(format!("{test_name}.db"));
    let database_url = format!("sqlite://{}", database_path.display());
    let config = test_config(database_url);
    let pool = connect_pool(&config)
        .await
        .expect("pool should connect");
    migrate(&pool).await.expect("migrations should apply");
    let router = router_from_pool(pool.clone(), &config);
    std::mem::forget(temp_dir);
    (router, pool)
}

async fn response_json(response: axum::response::Response) -> Value {
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body should collect")
        .to_bytes();
    serde_json::from_slice(&bytes).expect("body should be valid JSON")
}

fn bearer(api_key: Uuid) -> String {
    format!("Bearer {api_key}")
}

fn set_cookie_value(response: &axum::response::Response) -> String {
    response
        .headers()
        .get(header::SET_COOKIE)
        .expect("set-cookie header should exist")
        .to_str()
        .expect("set-cookie should be a valid string")
        .split(';')
        .next()
        .expect("cookie pair should exist")
        .to_owned()
}

#[tokio::test]
async fn migrations_are_idempotent() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let database_path = temp_dir.path().join("idempotent.db");
    let config = test_config(format!("sqlite://{}", database_path.display()));
    let pool = connect_pool(&config)
        .await
        .expect("pool should connect");

    migrate(&pool).await.expect("first migration run should succeed");
    migrate(&pool).await.expect("second migration run should succeed");

    let seeded_admin: Option<(String, i64)> = sqlx::query_as(
        "SELECT username, must_change_password FROM admins WHERE username = 'test'",
    )
    .fetch_optional(&pool)
    .await
    .expect("seed query should succeed");

    assert_eq!(seeded_admin, Some(("test".to_owned(), 1)));
}

#[tokio::test]
async fn api_crud_and_query_endpoints_work() {
    let (app, pool) = test_router("api_flow").await;
    let api_key = Uuid::new_v4();
    sqlx::query("INSERT INTO api_keys (key) VALUES (?1)")
        .bind(api_key.to_string())
        .execute(&pool)
        .await
        .expect("api key should be inserted");

    let create_author_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/authors")
                .header(header::AUTHORIZATION, bearer(api_key))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "name": "Jane Doe"
                    })
                    .to_string(),
                ))
                .expect("request should build"),
        )
        .await
        .expect("author request should succeed");
    assert_eq!(create_author_response.status(), StatusCode::CREATED);
    let created_author = response_json(create_author_response).await;
    let author_id = created_author["id"]
        .as_i64()
        .expect("author id should be present");

    let create_book_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/books")
                .header(header::AUTHORIZATION, bearer(api_key))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "title": "Rust In Practice",
                        "subtitle": "Service Patterns",
                        "description": "A practical backend guide.",
                        "isbn": "9780000000001",
                        "author_ids": [author_id],
                        "tags": ["Rust", "backend"]
                    })
                    .to_string(),
                ))
                .expect("request should build"),
        )
        .await
        .expect("book request should succeed");
    assert_eq!(create_book_response.status(), StatusCode::CREATED);
    let created_book = response_json(create_book_response).await;
    let book_id = created_book["id"]
        .as_i64()
        .expect("book id should be present");
    let first_tag_id = created_book["tags"][0]["id"]
        .as_i64()
        .expect("tag id should be present");

    let list_books_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/books")
                .header(header::AUTHORIZATION, bearer(api_key))
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("list books request should succeed");
    assert_eq!(list_books_response.status(), StatusCode::OK);
    let books = response_json(list_books_response).await;
    assert_eq!(books.as_array().expect("books should be an array").len(), 1);

    let by_author_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/books_by_author/{author_id}"))
                .header(header::AUTHORIZATION, bearer(api_key))
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("books by author request should succeed");
    assert_eq!(by_author_response.status(), StatusCode::OK);
    let by_author = response_json(by_author_response).await;
    assert_eq!(by_author[0]["id"].as_i64(), Some(book_id));

    let by_tag_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/books_by_tag/rust")
                .header(header::AUTHORIZATION, bearer(api_key))
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("books by tag request should succeed");
    assert_eq!(by_tag_response.status(), StatusCode::OK);
    let by_tag = response_json(by_tag_response).await;
    assert_eq!(by_tag[0]["id"].as_i64(), Some(book_id));

    let remove_tag_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/books_by_tag/{book_id}/{first_tag_id}"))
                .header(header::AUTHORIZATION, bearer(api_key))
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("remove tag request should succeed");
    assert_eq!(remove_tag_response.status(), StatusCode::NO_CONTENT);

    let delete_book_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/books/{book_id}"))
                .header(header::AUTHORIZATION, bearer(api_key))
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("delete book request should succeed");
    assert_eq!(delete_book_response.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn root_redirects_to_admin() {
    let (app, _) = test_router("root_redirect").await;

    let response = app
        .oneshot(
            Request::builder()
                .uri("/")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("root request should succeed");

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok()),
        Some("/admin")
    );
}

#[tokio::test]
async fn seed_admin_is_forced_to_change_password() {
    let (app, _) = test_router("admin_seed").await;

    let login_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/admin/login")
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from("username=test&password=test"))
                .expect("request should build"),
        )
        .await
        .expect("login request should succeed");
    assert_eq!(login_response.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        login_response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok()),
        Some("/admin/change-password")
    );
    let cookie = set_cookie_value(&login_response);

    let books_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/admin/books")
                .header(header::COOKIE, cookie.clone())
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("books request should succeed");
    assert_eq!(books_response.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        books_response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok()),
        Some("/admin/change-password")
    );

    let change_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/admin/change-password")
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(
                    "current_password=test&new_password=updated-pass",
                ))
                .expect("request should build"),
        )
        .await
        .expect("password change request should succeed");
    assert_eq!(change_response.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        change_response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok()),
        Some("/admin/books")
    );
}

#[tokio::test]
async fn admins_cannot_delete_themselves() {
    let temp_dir = tempfile::tempdir().expect("temp dir should be created");
    let database_path = temp_dir.path().join("self_delete.db");
    let database_url = format!("sqlite://{}", database_path.display());
    let config = test_config(database_url);
    let pool = connect_pool(&config)
        .await
        .expect("pool should connect");
    migrate(&pool).await.expect("migrations should apply");

    let repository = SqliteRepository::new(pool);
    let service = BookstoreService::new(repository, ArgonPasswordManager);
    let admin = service
        .create_admin(CreateAdmin {
            username: "second-admin".to_owned(),
            password: "secret".to_owned(),
        })
        .await
        .expect("admin should be created");

    let error = service
        .delete_admin(admin.id, admin.id)
        .await
        .expect_err("self-delete should be rejected");

    assert_eq!(
        error,
        bookstore_application::ApplicationError::Forbidden("admins cannot delete themselves")
    );
}
