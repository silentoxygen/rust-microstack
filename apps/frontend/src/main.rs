use anyhow::Result;
use axum::{extract::State, response::Html, routing::get, Router};
use clap::Parser;
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Clone)]
struct AppState {
    backend_url: String,
}

#[derive(Parser, Debug)]
#[command(name = "frontend", version, about = "Frontend UI server")]
struct Args {
    /// Listen address, e.g. 0.0.0.0:8080
    #[arg(long, env = "FRONTEND_LISTEN", default_value = "127.0.0.1:8080")]
    listen: String,

    /// Backend base URL, e.g. http://backend:8081
    #[arg(long, env = "BACKEND_URL", default_value = "http://127.0.0.1:8081")]
    backend_url: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let args = Args::parse();
    let state = AppState {
        backend_url: args.backend_url,
    };

    let app = Router::new()
        .route("/", get(index))
        .route("/healthz", get(healthz))
        .with_state(state)
        .layer(TraceLayer::new_for_http());

    let addr: SocketAddr = args.listen.parse()?;
    tracing::info!(%addr, "frontend listening");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn healthz() -> &'static str {
    "ok"
}

async fn index(State(state): State<AppState>) -> Html<String> {
    let backend = state.backend_url;
    let html = format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Rust 3‑App Stack</title>
  <style>
    body {{ font-family: system-ui, -apple-system, Segoe UI, Roboto, sans-serif; margin: 2rem; }}
    .card {{ max-width: 720px; padding: 1.25rem 1.5rem; border: 1px solid #ddd; border-radius: 12px; }}
    input, button {{ padding: .5rem .75rem; font-size: 1rem; }}
    code {{ background: #f5f5f5; padding: .2rem .35rem; border-radius: 6px; }}
    .row {{ display:flex; gap:.5rem; flex-wrap:wrap; align-items:center; }}
    .muted {{ color:#555; }}
    .out {{ white-space: pre-wrap; background:#0b1020; color:#e6e6e6; padding:1rem; border-radius:12px; }}
  </style>
</head>
<body>
  <div class="card">
    <h1>Rust 3‑App Stack</h1>
    <p class="muted">Frontend calls backend at <code>{backend}</code>.</p>

    <div class="row">
      <button id="helloBtn">Call /api/hello</button>
      <span id="helloOut" class="muted"></span>
    </div>

    <hr/>

    <h3>Key‑Value demo</h3>
    <div class="row">
      <input id="key" placeholder="key" />
      <input id="val" placeholder="value" />
      <button id="putBtn">PUT</button>
      <button id="getBtn">GET</button>
      <button id="delBtn">DEL</button>
    </div>

    <p class="muted">Result:</p>
    <div id="out" class="out">Ready.</div>
  </div>

<script>
const BACKEND = "{backend}";
const out = (msg) => document.getElementById("out").textContent = msg;

document.getElementById("helloBtn").onclick = async () => {{
  const r = await fetch(`${{BACKEND}}/api/hello`);
  document.getElementById("helloOut").textContent = await r.text();
}};

document.getElementById("putBtn").onclick = async () => {{
  const k = document.getElementById("key").value.trim();
  const v = document.getElementById("val").value;
  const r = await fetch(`${{BACKEND}}/api/kv/${{encodeURIComponent(k)}}`, {{
    method: "PUT",
    headers: {{ "Content-Type": "application/json" }},
    body: JSON.stringify({{ value: v }})
  }});
  out(await r.text());
}};

document.getElementById("getBtn").onclick = async () => {{
  const k = document.getElementById("key").value.trim();
  const r = await fetch(`${{BACKEND}}/api/kv/${{encodeURIComponent(k)}}`);
  out(await r.text());
}};

document.getElementById("delBtn").onclick = async () => {{
  const k = document.getElementById("key").value.trim();
  const r = await fetch(`${{BACKEND}}/api/kv/${{encodeURIComponent(k)}}`, {{
    method: "DELETE"
  }});
  out(await r.text());
}};
</script>
</body>
</html>"#,
        backend = backend
    );
    Html(html)
}
