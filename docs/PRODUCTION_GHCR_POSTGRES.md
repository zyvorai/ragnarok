# Production: GHCR images and PostgreSQL HA

Track **2** from [FIVE_TRACK_PLAN.md](./FIVE_TRACK_PLAN.md).

## GHCR images (recommended for remote hosts)

Build and push from your laptop or CI:

```bash
./scripts/publish-ghcr.sh
# or (manual only — not triggered on push to main):
# gh workflow run ghcr-images.yml
```

The `GHCR Images` GitHub Action runs on **version tags** (`v*`) and **workflow_dispatch** only, not on every `main` push (avoids billing failures on `main`).

Publish a release image:

```bash
git tag v0.4.1 && git push origin v0.4.1
# Or: gh workflow run ghcr-images.yml
```

Then deploy with `GHCR_TAG=0.4.1` (or matching tag).

Deploy without compiling on the node (~2 min instead of ~10 min):

```bash
USE_GHCR_IMAGES=1 GHCR_TAG=0.2.0 ./scripts/deploy-remote.sh <ephemeral-ip> operator
```

Environment:

| Variable | Default | Purpose |
|----------|---------|---------|
| `USE_GHCR_IMAGES` | (unset) | Set to `1` to skip remote compile and image build |
| `GHCR_TAG` | `0.2.0` | Image tag for `ghcr.io/zyvorai/ragnarok-*` |
| `GHCR_REGISTRY` | `ghcr.io/ssahani` | Registry prefix |
| `GHCR_IMAGE_PULL_SECRET` | (unset) | Name of `imagePullSecret` in namespace `ragnarok` (private GHCR) |

When `USE_GHCR_IMAGES=1`, deploy also sets `imagePullPolicy: Always` on backend/frontend Deployments.

Helm equivalent:

```bash
helm upgrade --install ragnarok ./charts/ragnarok \
  --set global.imageRegistry=ghcr.io/ssahani \
  --set backend.image.tag=0.2.0 \
  --set frontend.image.tag=0.2.0
```

## PostgreSQL (production data plane)

**Dev:** SQLite via `database-url` in `ragnarok-secrets` (default in `deploy-all-remote.sh`).

**Prod:** use the overlay or Helm Postgres:

```bash
kubectl apply -k k8s/overlays/prod
# or Helm with postgresql.enabled=true
```

Checklist:

1. Create the `ragnarok-postgresql` Secret first (commands at the top of `k8s/overlays/prod/postgresql.yaml`), or use Helm `--set postgresql.auth.password`.
2. Set `database-url` in secrets to `postgres://ragnarok:<password>@ragnarok-postgresql:5432/ragnarok`.
3. Backend runs migrations from `backend/migrations_postgres/` on startup.
4. Backup: `pg_dump` (see [DEPLOYMENT.md](./DEPLOYMENT.md)).

HA next steps (Track 2 P3): read replicas, connection pooling (PgBouncer), PDB + anti-affinity on Postgres StatefulSet.

## Security hardening (Track 2 P2)

- Set `CORS_ORIGINS` to your UI origin only
- Configure Ingress TLS (`k8s/base/ingress.yaml`)
- Use [k8s/examples/ragnarok-secrets.yaml](../k8s/examples/ragnarok-secrets.yaml) + ExternalSecrets
- Keep NetworkPolicies enabled (do not set `SKIP_NETWORK_POLICIES` in production)
- Rotate JWT secret and admin password after first login

## Upgrade path

1. Push new GHCR tag (`v0.4.1` or `main` SHA).
2. `USE_GHCR_IMAGES=1 GHCR_TAG=<tag> ./scripts/deploy-remote.sh <host> <user> --quick` for manifest-only, or full deploy to roll images.
3. Verify: `curl http://<host>:30062/health` and UI login.
