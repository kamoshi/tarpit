use crate::{archive, config::Config, limits::Limits, stream};
use axum::{
    Json, Router,
    extract::{ConnectInfo, Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Redirect, Response, sse::Sse},
    routing::get,
};
use std::sync::Arc;
use tower_http::{services::ServeDir, trace::TraceLayer};

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub limits: Limits,
}
pub fn router(config: Config) -> Router {
    let limits = Limits::new(config.clone());
    let state = AppState { config, limits };
    Router::new()
        .route("/", get(root))
        .route("/archive", get(archive_page))
        .route("/data-export/{token}", get(archive_page))
        .route("/api/archive/start", get(start))
        .route("/api/data_stream/{token}", get(data_stream))
        .route("/health", get(health))
        .nest_service("/assets", ServeDir::new(static_dir()))
        .layer(TraceLayer::new_for_http())
        .with_state(Arc::new(state))
}

fn static_dir() -> std::path::PathBuf {
    if let Ok(path) = std::env::var("ARCHIVE_STATIC_DIR") {
        return path.into();
    }
    let local = std::path::PathBuf::from("static");
    if local.exists() {
        return local;
    }
    std::env::current_exe()
        .ok()
        .and_then(|p| {
            p.parent()
                .and_then(|p| p.parent())
                .map(|p| p.join("static"))
        })
        .unwrap_or(local)
}
async fn root() -> Redirect {
    Redirect::temporary("/archive")
}
async fn archive_page() -> Response {
    (
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/html; charset=utf-8"),
        )],
        include_str!("../static/index.html"),
    )
        .into_response()
}
async fn start(State(state): State<Arc<AppState>>) -> Json<crate::models::ArchiveMetadata> {
    Json(archive::new_session(&state.config))
}
async fn health() -> &'static str {
    "ok\n"
}
async fn data_stream(
    State(state): State<Arc<AppState>>,
    Path(_token): Path<String>,
    client: ConnectInfo<std::net::SocketAddr>,
) -> Response {
    if !state.config.streaming_enabled {
        return (StatusCode::SERVICE_UNAVAILABLE, "streaming disabled\n").into_response();
    }
    let ip = client.0.ip();
    match state.limits.admit(ip).await {
        Ok(permit) => {
            tracing::info!(%ip, "archive stream started");
            let s = stream::make_stream(state.config.clone(), permit);
            let mut response = Sse::new(s)
                .keep_alive(axum::response::sse::KeepAlive::default())
                .into_response();
            response
                .headers_mut()
                .insert("x-accel-buffering", HeaderValue::from_static("no"));
            response
        }
        Err("rate limit") => {
            tracing::warn!(%ip, "archive stream rate limited");
            (StatusCode::TOO_MANY_REQUESTS, "rate limit exceeded\n").into_response()
        }
        Err(_) => {
            tracing::warn!(%ip, "archive stream capacity limited");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                "stream capacity exhausted\n",
            )
                .into_response()
        }
    }
}
