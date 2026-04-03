#![deny(missing_docs)]

//! Server bootstrap for the bookstore service.

mod config;
mod error;
mod telemetry;

use std::{net::SocketAddr, str::FromStr};

use bookstore_application::BookstoreService;
use bookstore_infra_sqlite::{ArgonPasswordManager, SqliteInfrastructureError, SqliteRepository};
use bookstore_web::build_router;
pub use config::Config;
pub use error::ServerError;
use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};
use tracing::info;

/// Builds the Axum router using an existing SQLite pool.
///
/// This function does not apply migrations. Call [`migrate`] before serving requests.
pub fn router_from_pool(pool: SqlitePool, config: &Config) -> axum::Router {
    let repository = SqliteRepository::new(pool);
    let service = BookstoreService::new(repository, ArgonPasswordManager);
    build_router(service, config.web_config())
}

/// Applies the embedded SQLx migrations to the supplied SQLite pool.
pub async fn migrate(pool: &SqlitePool) -> Result<(), ServerError> {
    let migrations_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    sqlx::migrate::Migrator::new(migrations_dir.as_path())
        .await
        .map_err(ServerError::Migrate)?
        .run(pool)
        .await
        .map_err(ServerError::Migrate)
}

/// Connects to the configured SQLite database and returns a pool.
pub async fn connect_pool(config: &Config) -> Result<SqlitePool, ServerError> {
    prepare_database_path(&config.database_url)?;

    let options = SqliteConnectOptions::from_str(&config.database_url)
        .map_err(ServerError::DatabaseUrl)?
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal);
    SqlitePoolOptions::new()
        .max_connections(config.database_max_connections)
        .connect_with(options)
        .await
        .map_err(|error| ServerError::Infrastructure(SqliteInfrastructureError::Connect(error)))
}

/// Runs the bookstore server until shutdown.
pub async fn run(config: Config) -> Result<(), ServerError> {
    let telemetry = telemetry::install(&config)?;
    let pool = connect_pool(&config).await?;
    migrate(&pool).await?;
    let router = router_from_pool(pool, &config);
    let address: SocketAddr = config.bind_address.parse().map_err(ServerError::BindAddress)?;
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .map_err(ServerError::Bind)?;
    info!(
        bind_address = %address,
        local_admin_url = %local_admin_url(address),
        "bookstore server is listening"
    );

    let result = axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(ServerError::Serve);

    telemetry.shutdown();
    result
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    ctrl_c.await;
}

fn prepare_database_path(database_url: &str) -> Result<(), ServerError> {
    if database_url == "sqlite::memory:" {
        return Ok(());
    }

    let Some(path) = database_url.strip_prefix("sqlite://") else {
        return Ok(());
    };
    let path = path.split('?').next().unwrap_or(path);
    let database_path = std::path::Path::new(path);
    let Some(parent) = database_path.parent() else {
        return Ok(());
    };
    if parent.as_os_str().is_empty() {
        return Ok(());
    }
    std::fs::create_dir_all(parent).map_err(ServerError::CreateDataDir)
}

fn local_admin_url(address: SocketAddr) -> String {
    let host = if address.ip().is_unspecified() {
        "127.0.0.1".to_owned()
    } else {
        address.ip().to_string()
    };
    format!("http://{host}:{}/admin", address.port())
}
