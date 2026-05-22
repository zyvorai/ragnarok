# Development Guide

## Prerequisites

- Rust 1.75+
- Node.js 20+
- Docker (optional, for compose)
- Kubernetes cluster with KubeVirt (for integration testing)

## Setup

```bash
make setup   # runs scripts/dev-setup.sh
```

## Backend

```bash
cd backend
export DATABASE_URL="sqlite://ragnarok.db"
export JWT_SECRET="dev-secret-change-me"
cargo run
```

API: http://127.0.0.1:5010

## Frontend

```bash
cd frontend
npm install
npm run dev
```

UI: http://localhost:5173 (proxies API per Vite config)

## Tests

```bash
make test              # backend + frontend unit tests
make test-e2e          # Playwright smoke (serves built frontend)
cd backend && cargo test --test postgres_smoke -- --ignored  # needs Postgres
```

## CLI

```bash
cd backend && cargo build --bin rgn
export RAGNAROK_TOKEN="..."
./target/debug/rgn vms list
```

## Lint / format

```bash
make fmt
make lint
make helm-lint
```

See [CONTRIBUTING.md](../CONTRIBUTING.md) and [CONFIGURATION.md](CONFIGURATION.md).
