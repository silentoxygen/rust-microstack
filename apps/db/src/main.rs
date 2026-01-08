use anyhow::Result;
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{delete, get, put},
    Json, Router,
};
use clap::Parser;
use serde::{Deserialize, Serialize};
use sled::Db;
use std::{net::SocketAddr, path::PathBuf, sync::Arc};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Clone)]
struct AppState {
    db: Arc<Db>,
    api_key: String,
}

#[derive(Parser, Debug)]
#[command(name = "db", version, about = "Simple KV database (sled-backed)")]
struct Args {
    #[arg(long, env = "DB_LISTEN", default_value = "127.0.0.1:9090")]
    listen: String,

    #[arg(long, env = "DB_DATA_DIR", default_value = "./data")]
    data_dir: PathBuf,

    #[arg(long, env = "DB_API_KEY", default_value = "devkey")]
    api_key: String,
}

#[derive(Debug, Deserialize)]
struct PutBody {
    value: String,
}

#[derive(Debug, Serialize)]
struct OkResp {
    ok: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let args = Args::parse();
    let db = sled::open(&args.data_dir)?;
    let state = AppState {
        db: Arc::new(db),
        api_key: args.api_key,
    };

    let app = Router::new()
        .route("/healthz", get(healthz))
        .route("/get/:key", get(kv_get))
        .route("/set/:key", put(kv_put))
        .route("/del/:key", delete(kv_del))
        .with_state(state)
        .layer(TraceLayer::new_for_http());

    let addr: SocketAddr = args.listen.parse()?;
    tracing::info!(%addr, "db listening");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn healthz() -> &'static str {
    "ok"
}

fn require_key(headers: &HeaderMap, expected: &str) -> Result<(), ApiError> {
    match headers.get("x-api-key").and_then(|v| v.to_str().ok()) {
        Some(got) if constant_time_eq(got.as_bytes(), expected.as_bytes()) => Ok(()),
        _ => Err(ApiError::Unauthorized),
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut x: u8 = 0;
    for i in 0..a.len() {
        x |= a[i] ^ b[i];
    }
    x == 0
}

async fn kv_get(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    require_key(&headers, &st.api_key)?;
    let k = key.into_bytes();
    match st.db.get(k).map_err(ApiError::db)? {
        Some(v) => Ok((StatusCode::OK, String::from_utf8_lossy(&v).to_string())),
        None => Ok((StatusCode::NOT_FOUND, "not found".to_string())),
    }
}

async fn kv_put(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(key): Path<String>,
    Json(body): Json<PutBody>,
) -> Result<impl IntoResponse, ApiError> {
    require_key(&headers, &st.api_key)?;
    st.db
        .insert(key.into_bytes(), body.value.into_bytes())
        .map_err(ApiError::db)?;
    st.db.flush().map_err(ApiError::db)?;
    Ok((StatusCode::OK, Json(OkResp { ok: true })))
}

async fn kv_del(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(key): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    require_key(&headers, &st.api_key)?;
    st.db.remove(key.into_bytes()).map_err(ApiError::db)?;
    st.db.flush().map_err(ApiError::db)?;
    Ok((StatusCode::OK, Json(OkResp { ok: true })))
}

#[derive(thiserror::Error, Debug)]
enum ApiError {
    #[error("unauthorized")]
    Unauthorized,
    #[error("db error: {0}")]
    Db(String),
}

impl ApiError {
    fn db(e: impl std::fmt::Display) -> Self {
        ApiError::Db(e.to_string())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        match self {
            ApiError::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized").into_response(),
            _ => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()).into_response(),
        }
    }
}
