# Rust 3‑App Stack (Frontend + Backend + Simple DB)

This repository contains three Rust applications in a single Cargo workspace:

- **frontend**: small web UI server (HTML + JS) that calls the backend
- **backend**: JSON API that talks to the DB service
- **db**: minimal key-value database service backed by `sled` (on-disk)

## Quick start (Docker Compose)

```bash
docker compose up --build
```

Open:
- Frontend: http://localhost:8080
- Backend health: http://localhost:8081/healthz

## Destroy
```bash
docker compose down -v
```

## Security notes
- Containers run as **non-root** users.
- `db` is **not exposed** to the host; only `backend` can reach it on the internal Docker network.
- `db` requires an API key header `X-API-Key` set via env `DB_API_KEY` (wired through compose).
