# Migration guides

## SQLite → PostgreSQL

1. Deploy PostgreSQL (`k8s/overlays/prod/postgresql.yaml` or Helm `postgresql.enabled=true`).
2. Set `DATABASE_URL=postgresql://user:pass@host:5432/ragnarok` on the backend.
3. Restart the API — migrations run from `backend/migrations_postgres/` automatically.
4. Re-create users via `/users` or seed `RAGNAROK_USERS` (SQLite user rows are not auto-migrated).

## Local images → GHCR

```bash
./scripts/publish-ghcr.sh
kubectl apply -k k8s/overlays/prod
```

Ensure `imagePullSecrets` reference a GHCR PAT if the cluster cannot pull anonymously.

## Velero backup policies

Enable policies in Platform → Backups. The background worker syncs Velero `Schedule` CRs every 5 minutes. Manual sync: `POST /api/v1/backups/policies/sync-velero` (admin).

## Standard → confidential fabric

See [guides/MIGRATION-CONFIDENTIAL-FABRIC.md](./guides/MIGRATION-CONFIDENTIAL-FABRIC.md) for RuntimePool, Kata, SPIRE, trust domains, and rollback.
