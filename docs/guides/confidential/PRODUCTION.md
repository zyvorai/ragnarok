# Confidential platform — production checklist

Use this guide when promoting the Ragnarok confidential fabric from dev/staging to production.

## Pre-flight

1. Run `./scripts/confidential-platform-verify.sh` against the target API (`API_BASE`, admin credentials).
2. Confirm fabric readiness: `GET /api/v1/confidential/fabric/readiness` — CoCo namespace, SPIRE agent, runtime pools, and RuntimeClasses should report healthy or expected advisory states.
3. Review platform summary: `GET /api/v1/confidential/platform/summary` — phase should be **Operational** with at least one pool in Ready.

## Operator

- Deploy the confidential operator with leader election (`LEADER_ELECT=true`, default).
- `RagnarokInstance` CRs expose status conditions:
  - **Reconciled** — reconcile loop completed without fatal errors
  - **BackendReady** — backend Deployment has ready replicas
  - **FrontendReady** — UI Deployment has ready replicas
- `RuntimePool` CRs expose **NodesSynced** and **PoolReady** after node label sync.

Install: `./scripts/install-confidential-operator.sh`

## Trust policy

1. Draft policy JSON (see `RAGNAROK_TRUST_POLICY` in [docs/CONFIDENTIAL.md](../../CONFIDENTIAL.md)).
2. Dry-run: `POST /api/v1/confidential/trust-policy/validate` with `{ "policy": { "require": ["attestation_required"] } }`.
3. Set `RAGNAROK_TRUST_POLICY` on the backend Deployment only after validation passes.
4. Enable enforcement gradually: scheduler webhook → VM create gate → Kata workloads.

## Governance & audit

- Configure trust domains before multi-tenant production (`/governance/trust-domains`).
- Export audit regularly: `GET /governance/confidential-audit/export`.
- For sovereign deployments, set region lock and verify `GET /confidential/sovereign/status`.

## Performance

- Runtime pool inventory is cached (`RAGNAROK_POOL_CACHE_TTL_SECS`, default 15s) to reduce API load on large clusters.
- Tune operator reconcile interval via `RECONCILE_INTERVAL` (default 30s).

## Performance caches

| Variable | Default | Purpose |
|----------|---------|---------|
| `RAGNAROK_POOL_CACHE_TTL_SECS` | 15 | Runtime pool inventory |
| `RAGNAROK_FABRIC_PROBE_CACHE_TTL_SECS` | 15 | CoCo / RuntimeClass probes |
| `RAGNAROK_TEE_INVENTORY_CACHE_TTL_SECS` | 15 | Node TEE label inventory |

## Network policy

Apply base network policies and operator allow rules:

- `k8s/base/network-policies.yaml`
- `deploy/confidential/allow-operator-network-policy.yaml`

## Monitoring

- Built-in dashboards: Intelligence hub → Monitoring, or `GET /api/v1/observability/dashboards`.
- Grafana: see [deploy/monitoring/README.md](../../../deploy/monitoring/README.md).

## Rollback

- Disable trust enforcement env vars (`RAGNAROK_TRUST_ENFORCE`, strict `RAGNAROK_TRUST_POLICY`).
- Scale operator to zero if pool label sync must stop immediately.
- Pools fall back to built-in specs when CRDs are absent; cluster node labels may retain stale pool keys until operator resumes.
