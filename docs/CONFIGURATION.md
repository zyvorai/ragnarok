# Configuration

Environment variables for the backend (also set via Helm `backend.env`).

## Core

| Variable | Default | Description |
|----------|---------|-------------|
| `PORT` | `5010` | HTTP listen port |
| `DATABASE_URL` | (required) | `sqlite:path?mode=rwc` or `postgres://...` (sqlx Any format) |
| `JWT_SECRET` | (required) | JWT signing key |
| `JWT_EXPIRY` | `3600` | Token lifetime (seconds) |
| `DEFAULT_NAMESPACE` | `default` | VM namespace when not specified |
| `KUBECONFIG` | in-cluster | Path to kubeconfig for default cluster |

## Multi-cluster

Register clusters in the UI (Platform → Clusters) or API. Each entry needs `kubeconfig_path` readable by the backend pod. Requests use header `X-Cluster-Id`.

## Auth

| Variable | Description |
|----------|-------------|
| `RAGNAROK_OIDC_*` | OIDC issuer, client, redirect (see routes/oidc) |
| LDAP | Configured via Settings API / UI panel |

## Observability

| Variable | Description |
|----------|-------------|
| `RAGNAROK_PROMETHEUS_URL` | Prometheus for metrics |
| `RAGNAROK_GRAFANA_URL` | Grafana link / iframe in Settings |
| `RAGNAROK_RATE_LIMIT_PER_MINUTE` | Per-IP rate limit (default 120) |
| `RAGNAROK_SHUTDOWN_TIMEOUT` | Graceful shutdown seconds |

## AI / NLP

| Variable | Description |
|----------|-------------|
| `OPENAI_API_KEY` | Optional LLM for natural language parsing |
| `OPENAI_BASE_URL` | OpenAI-compatible endpoint |
| `OPENAI_MODEL` | Model name |

Without OpenAI, NLP uses built-in heuristics.

## Velero / backups

Velero CRDs must exist in the target cluster for DR and backup list/restore APIs.

See [DEPLOYMENT.md](DEPLOYMENT.md) for production checklist.
