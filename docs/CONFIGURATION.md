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
| `RAGNAROK_OIDC_ISSUER` / `OIDC_ISSUER` | OIDC issuer URL (e.g. `http://host:30180/realms/ragnarok`) |
| `RAGNAROK_OIDC_CLIENT_ID` / `OIDC_CLIENT_ID` | Confidential client id |
| `RAGNAROK_OIDC_CLIENT_SECRET` / `OIDC_CLIENT_SECRET` | Client secret (pass at deploy; never commit) |
| `RAGNAROK_OIDC_REDIRECT_URI` / `OIDC_REDIRECT_URI` | SPA callback, e.g. `http://<ui-host>:30061/auth/callback` |
| `RAGNAROK_OIDC_ADMIN_GROUPS` | Comma-separated IdP groups → Admin (default unset) |
| `RAGNAROK_OIDC_DEVELOPER_GROUPS` | Comma-separated IdP groups → Developer |
| `RAGNAROK_ADMIN_PASSWORD` | Local break-glass password used by deploy (hashed into secret) |
| LDAP | Configured via Settings API / UI panel |

Also accepted when set by deploy: `OIDC_AUTHORIZATION_ENDPOINT`, `OIDC_TOKEN_ENDPOINT`, `OIDC_USERINFO_ENDPOINT` (prefer these over discovery on the login path).

**Full OIDC wiring guide:** [OIDC.md](OIDC.md) — provision Keycloak, `--with-oidc` deploy, hostNetwork IdP proxy, verify, troubleshoot.

Keycloak notes (same pattern as zeus-os):

- Register the **SPA** redirect URI `/auth/callback` (not a backend-only path).
- Request scopes `openid profile email` only — put `groups` on the client Group Membership mapper, do not add `groups` as a scope.
- HTTP-only Keycloak needs realm `sslRequired=NONE` or discovery returns “HTTPS required”.
- Provision: `./scripts/provision-keycloak-ragnarok-oidc.sh` then deploy with `--with-oidc` (see `contrib/zyvorai-oidc-keycloak.env.example`).
- `--with-oidc` applies [`k8s/base/oidc-idp-proxy.yaml`](../k8s/base/oidc-idp-proxy.yaml) via [`scripts/lib/apply-oidc-remote.sh`](../scripts/lib/apply-oidc-remote.sh): hostNetwork nginx so the backend can exchange tokens when pod egress to the IdP is blocked. Browser authorize still hits the public issuer. Do not install ad-hoc host proxies by hand.

## Observability

| Variable | Description |
|----------|-------------|
| `RAGNAROK_PROMETHEUS_URL` | Prometheus for metrics |
| `RAGNAROK_GRAFANA_URL` | Grafana link / iframe in Settings |
| `RAGNAROK_RATE_LIMIT_PER_MINUTE` | Per-IP rate limit (default 120) |
| `RAGNAROK_SHUTDOWN_TIMEOUT` | Graceful shutdown seconds |
| `RAGNAROK_TRUSTED_PROXIES` | Comma-separated CIDRs/IPs (e.g. `10.0.0.0/8`) of reverse proxies allowed to set `X-Forwarded-For`/`X-Real-IP`. Empty (default) trusts nothing — rate limiters key off the raw TCP peer. Required in any deployment behind an ingress/reverse proxy (Helm ingress, `k8s/base/ingress.yaml`) or every client shares one rate-limit bucket. |

## AI / NLP

| Variable | Description |
|----------|-------------|
| `OPENAI_API_KEY` | Optional LLM for natural language parsing |
| `OPENAI_BASE_URL` | OpenAI-compatible endpoint |
| `OPENAI_MODEL` | Model name |

Without OpenAI, NLP uses built-in heuristics.

## Licensing / evaluation token

Evaluation requires a signed **`trial.token`** (Ed25519 JWT). Expiry is in the token — wiping the database does not extend a trial.

| Variable | Description |
|----------|-------------|
| `RAGNAROK_TRIAL_TOKEN` | JWT string (preferred env name) |
| `RAGNAROK_LICENSE_KEY` | Legacy alias for the same JWT |
| `RAGNAROK_TRIAL_TOKEN_FILE` | Path to a token file (default search: `./trial.token`, `/app/trial.token`, `~/.config/ragnarok/trial.token`) |
| `RAGNAROK_TRIAL_PUBLIC_KEY_B64` | Override embedded public key (tests / key rotation only) |

Helm: `--set license.key=<jwt>` or `license.existingSecret` (data key `license.key`).

Status: `GET /api/v1/license/status` (public). Full guide: [LICENSING.md](LICENSING.md).

## Velero / backups

Velero CRDs must exist in the target cluster for DR and backup list/restore APIs.

See [DEPLOYMENT.md](DEPLOYMENT.md) for production checklist.
