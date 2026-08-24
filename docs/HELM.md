# Helm Deployment

Chart path: `charts/ragnarok/`

## Install

```bash
helm dependency update ./charts/ragnarok
helm install ragnarok ./charts/ragnarok -n ragnarok --create-namespace -f my-values.yaml
```

## Required values

| Value | Description |
|-------|-------------|
| `security.jwtSecret` | JWT signing secret (override in production) |
| `backend.database.url` | SQLite or PostgreSQL URL |
| `postgresql.auth.password` | When using bundled Postgres |

## License / evaluation token

Evaluation needs a signed **`trial.token`** (Ed25519 JWT) shipped in the package or
set via Helm/env. There is no keyless DB clock.

| Method | How |
|--------|-----|
| File | Mount/place `trial.token` next to the binary (or at `/app/trial.token`) |
| Env | `RAGNAROK_TRIAL_TOKEN=<jwt>` or `RAGNAROK_LICENSE_KEY=<jwt>` |
| Helm | `--set license.key=<jwt>` or `license.existingSecret` |

See [LICENSING.md](LICENSING.md) for status checks, renewals, and troubleshooting.

## GHCR images

Set `global.imageRegistry: ghcr.io/ssahani` and image tags matching your release (see [VERSIONING.md](VERSIONING.md)).

## Production overlay

```bash
kubectl apply -k k8s/overlays/prod
```

See [DEPLOYMENT.md](DEPLOYMENT.md) for HA, ingress, and secrets.

## Upgrade

```bash
helm upgrade ragnarok ./charts/ragnarok -n ragnarok -f my-values.yaml
```

Backend runs SQLx migrations on startup for both SQLite and PostgreSQL.
