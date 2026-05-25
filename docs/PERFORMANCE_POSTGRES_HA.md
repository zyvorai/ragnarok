# Postgres HA notes (Track 2 P3)

The production overlay (`k8s/overlays/prod`) includes:

- **PodDisruptionBudget** on `ragnarok-postgresql` (`postgresql-pdb.yaml`)
- **Anti-affinity** and **3 replicas** via `postgresql-ha-patch.yaml` (scheduling spread)

## Current limitation

The bundled Bitnami PostgreSQL StatefulSet is still a **single writable primary**. Running `replicas: 3` without replication creates multiple independent data directories — use this patch only when you have moved to a replicated chart (CloudNativePG, Zalando, or Bitnami with `architecture: replication`).

## Recommended next step for true HA

1. Deploy CloudNativePG or Bitnami PostgreSQL HA with synchronous replicas.
2. Point `database-env-patch.yaml` at the primary service DNS name.
3. Add PgBouncer in front of read/write endpoints for the API Deployment.

## Performance tuning

- Set `shared_buffers` and `max_connections` via ConfigMap for your workload.
- Use connection pooling in the API (`DATABASE_URL` → PgBouncer service).
- Monitor disk latency on PVCs backing `volumeClaimTemplates`.
