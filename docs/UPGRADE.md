# Upgrade runbook (Track 2 P2)

## Before you upgrade

1. Backup SQLite: `kubectl exec -n ragnarok deploy/ragnarok-backend -- cp /app/data/ragnarok.db /tmp/backup.db` (or volume snapshot).
2. Backup Postgres: `pg_dump` from [PRODUCTION_GHCR_POSTGRES.md](./PRODUCTION_GHCR_POSTGRES.md).
3. Note current image digests: `kubectl get deploy -n ragnarok -o jsonpath='{.items[*].spec.template.spec.containers[*].image}'`.

## Standard rolling upgrade (on-node build)

```bash
./scripts/deploy-remote.sh <host> <user>
```

## GHCR upgrade (no compile on node)

```bash
./scripts/publish-ghcr.sh   # or wait for CI ghcr-images workflow
USE_GHCR_IMAGES=1 GHCR_TAG=<tag> ./scripts/deploy-remote.sh <host> <user>
```

If pulls fail, ensure images are public or create `imagePullSecret` and set `GHCR_IMAGE_PULL_SECRET=ghcr-credentials` when deploying.

## Database migrations

Backend runs SQLx migrations on startup. After upgrading the binary, watch logs for migration errors.

New columns (e.g. `extra_permissions`) apply automatically via `008_user_extra_permissions.sql`.

## Rollback

1. `kubectl rollout undo deployment/ragnarok-backend -n ragnarok`
2. `kubectl rollout undo deployment/ragnarok-frontend -n ragnarok`
3. Restore DB from backup if schema/data changed.

## Verify

```bash
curl -sf http://<host>:30062/health
curl -sf -X POST http://<host>:30062/api/v1/auth/login -H 'Content-Type: application/json' \
  -d "{\"username\":\"admin\",\"password\":\"${ADMIN_PASS}\"}"
```

`ADMIN_PASS` is the password generated (and printed once) by the original `deploy-prod.sh`/`deploy-all-remote.sh` run, also saved to `~/.ragnarok/deploy-<host>.env`. An upgrade does not rotate it.

Open UI at `http://<host>:30061` and confirm `/roles`, `/observability` cluster cards.
