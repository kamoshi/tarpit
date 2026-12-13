use archive_tarpit::{config::Config, routes};
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing();
    let config = Config::from_env().map_err(std::io::Error::other)?;
    let addr: SocketAddr = config.bind_address.parse()?;
    let app = routes::router(config);
    tracing::info!(%addr, "archive tarpit listening");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown())
    .await?;
    Ok(())
}

fn init_tracing() {
    use tracing_subscriber::{EnvFilter, fmt};

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("archive_tarpit=info,tower_http=info"));
    if std::env::var("LOG_FORMAT").as_deref() == Ok("pretty") {
        fmt()
            .with_env_filter(filter)
            .with_target(true)
            .compact()
            .init();
    } else {
        fmt()
            .with_env_filter(filter)
            .with_target(true)
            .json()
            .init();
    }
}

async fn shutdown() {
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("shutdown requested");
}
