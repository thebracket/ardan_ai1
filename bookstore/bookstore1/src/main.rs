use std::net::SocketAddr;

use bookstore1::{build_app, config::Config, error::AppError};
use tokio::net::TcpListener;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    dotenvy::dotenv().ok();
    init_tracing();

    let config = Config::from_env()?;
    let bind_addr = config.bind_addr;
    let app = build_app(config).await?;
    serve(app, bind_addr).await?;

    Ok(())
}

async fn serve(app: axum::Router, bind_addr: SocketAddr) -> Result<(), AppError> {
    let listener = TcpListener::bind(bind_addr).await?;
    tracing::info!("listening on {}", bind_addr);
    axum::serve(listener, app).await?;
    Ok(())
}

fn init_tracing() {
    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("bookstore1=info,tower_http=info")),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
}
