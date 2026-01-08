use anyhow::{Context, Result};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Clone)]
struct AppState {
    db_url: String,
    db_api_key: String,
    client: reqwest::Client,
}

#[derive(Parser, Debug)]
#[command(name = "backend", version, about = "Backend API")]
struct Args {
    #[arg(long, env = "BACKEND_LISTEN", default_value = "127.0.0.1:8081")]
    listen: String,

    #[arg(long, env = "DB_URL", default_value = "http://127.0.0.1:9090")]
    db_url: String,

    #[arg(long, env = "DB_API_KEY", default_value = "devkey")]
    db_api_key: String,
}

#[derive(Debug, Serialize)]
struct Hello {
    message: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct PutBody {
    value: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let args = Args::parse();

    let state = AppState {
        db_url: args.db_url.trim_end_matches('/').to_string(),
        db_api_key: args.db_api_key,
        client: reqwest::Client::builder()
            .user_agent("rust-three-apps-backend/0.1")
            .build()
            .context("build reqwest client")?,
    };

    let app = Router::new()
        .route("/healthz", get(healthz))
        .route("/api/hello", get(hello))
        .route("/api/kv/:key", get(kv_get).put(kv_put).delete(kv_del))
        .with_state(state)
        .layer(TraceLayer::new_for_http());

    let addr: SocketAddr = args.listen.parse()?;
    tracing::info!(%addr, "backend listening");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn healthz() -> &'static str {
    "ok"
}

async fn hello() -> impl IntoResponse {
    Json(Hello {
        message: "hello from backend".to_string(),
    })
}

async fn kv_get(
    State(st): State<AppState>,
    Path(key): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let url = format!("{}/get/{}", st.db_url, urlencoding::encode(&key));
    let resp = st
        .client
        .get(url)
        .header("X-API-Key", st.db_api_key)
        .send()
        .await
        .map_err(ApiError::upstream)?;

    let status = resp.status();
    let text = resp.text().await.map_err(ApiError::upstream)?;
    Ok((status, text))
}

async fn kv_put(
    State(st): State<AppState>,
    Path(key): Path<String>,
    Json(body): Json<PutBody>,
) -> Result<impl IntoResponse, ApiError> {
    let url = format!("{}/set/{}", st.db_url, urlencoding::encode(&key));
    let resp = st
        .client
        .put(url)
        .header("X-API-Key", st.db_api_key)
        .json(&body)
        .send()
        .await
        .map_err(ApiError::upstream)?;

    let status = resp.status();
    let text = resp.text().await.map_err(ApiError::upstream)?;
    Ok((status, text))
}

async fn kv_del(
    State(st): State<AppState>,
    Path(key): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let url = format!("{}/del/{}", st.db_url, urlencoding::encode(&key));
    let resp = st
        .client
        .delete(url)
        .header("X-API-Key", st.db_api_key)
        .send()
        .await
        .map_err(ApiError::upstream)?;

    let status = resp.status();
    let text = resp.text().await.map_err(ApiError::upstream)?;
    Ok((status, text))
}

#[derive(thiserror::Error, Debug)]
enum ApiError {
    #[error("upstream error: {0}")]
    Upstream(String),
}

impl ApiError {
    fn upstream(e: impl std::fmt::Display) -> Self {
        ApiError::Upstream(e.to_string())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        (StatusCode::BAD_GATEWAY, self.to_string()).into_response()
    }
}
