# Postgres HA notes (Track 2 P3)

The production overlay (`k8s/overlays/prod`) includes:

- **PodDisruptionBudget** on `ragnarok-postgresql` (`postgresql-pdb.yaml`)
- **Anti-affinity** and **3 replicas** via `postgresql-ha-patch.yaml` (scheduling spread)

## Current limitation

The bundled Bitnami PostgreSQL StatefulSet is still a **single writable primary**. Running `replicas: 3` without replication creates multiple independent data directories — use this patch only when you have moved to a replicated chart (CloudNativePG, Zalando, or Bitnami with `architecture: replication`).

## Recommended next step for true HA

1. Install the [CloudNativePG operator](https://cloudnative-pg.io/documentation/current/installation/).
2. Apply `k8s/overlays/prod/cloudnativepg-cluster.yaml` (3-instance cluster `ragnarok-pg`).
3. Set `database-url-cnpg` in secret `ragnarok-postgresql` to `postgresql://postgres:PASSWORD@ragnarok-pg-rw:5432/ragnarok`.
4. Apply `database-env-patch-cnpg.yaml` instead of `database-env-patch.yaml` in `kustomization.yaml` patches.
5. Scale down or remove the single-replica `postgresql.yaml` StatefulSet to avoid split brain.
6. Add PgBouncer in front of read/write endpoints for heavy connection loads.

## Performance tuning

- Set `shared_buffers` and `max_connections` via ConfigMap for your workload.
- Use connection pooling in the API (`DATABASE_URL` → PgBouncer service).
- Monitor disk latency on PVCs backing `volumeClaimTemplates`.
