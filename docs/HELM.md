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

## License key

No key needed to start — the deployment runs fully for 30 days from first startup
(keyless trial). To install a key after that, either `--set license.key=...` or point
`license.existingSecret` at a pre-created Secret. See [LICENSING.md](LICENSING.md) for
all three install methods, checking trial status, and troubleshooting.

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
