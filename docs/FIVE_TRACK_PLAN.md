# Five-track product plan (post-login UX)

Execution plan for the five major feature tracks after auth/login polish. Language/i18n is out of scope here.

| Track | Goal | MVP (done / next) |
|-------|------|-------------------|
| **1 — RBAC** | Enterprise roles & UI | ✅ Matrix + `/roles`; ✅ R2 UI gates; ✅ R3 extra permissions; ✅ R2b namespace ACL on VM routes |
| **2 — Production** | Repeatable prod deploy | ✅ GHCR runbook + `USE_GHCR_IMAGES` + pull secrets; ✅ P2 ExternalSecret overlay + docs; ✅ P3 PDB/anti-affinity patch + HA guide |
| **3 — Monitoring** | In-app observability | ✅ Grafana embed; ✅ M2 cluster metrics cards on Observability |
| **4 — Operator** | Day-2 install | ✅ Service/Ingress; ✅ O2 `databaseUrl` → Secret + `DATABASE_URL` env |
| **5 — SDK / IaC** | Integrations | ✅ openapi.yaml + clients; ✅ [TERRAFORM_REGISTRY_PUBLISH.md](./TERRAFORM_REGISTRY_PUBLISH.md) |

## Track 1 — RBAC (phases R1–R3)

- **R1 (MVP):** ✅ `GET /api/v1/rbac/matrix`, Roles & Permissions UI
- **R2:** ✅ `usePermissions` hook; VM delete/bulk delete; Create VM; Users/Roles nav
- **R2b:** ✅ `parse_vm_id_for_claims` on VM/metrics/bulk/storage/network/hardware/migrations/console/AI routes; multi-ns list
- **R3:** ✅ Per-user `extra_permissions` + custom role templates; ✅ session revoke; ✅ TOTP MFA

## Track 2 — Production (phases P1–P3)

- **P1 (MVP):** [PRODUCTION_GHCR_POSTGRES.md](./PRODUCTION_GHCR_POSTGRES.md), `USE_GHCR_IMAGES=1` on `deploy-all-remote.sh`
- **P2:** ✅ ExternalSecret in prod overlay + [EXTERNAL_SECRETS_SETUP.md](./EXTERNAL_SECRETS_SETUP.md); ✅ [CILIUM_NETPOL_CHECKLIST.md](./CILIUM_NETPOL_CHECKLIST.md)
- **P3:** ✅ PDB + anti-affinity patch + [PERFORMANCE_POSTGRES_HA.md](./PERFORMANCE_POSTGRES_HA.md) (replicated chart still recommended)

## Track 3 — Monitoring (phases M1–M2)

- **M1 (MVP):** ✅ `GrafanaPanel` on `/observability`
- **M2:** ✅ `ClusterMetricsCards` on Observability (`GET /metrics/cluster`)

## Track 4 — Operator (phases O1–O2)

- **O1 (MVP):** ✅ Service + Ingress
- **O2:** ✅ DB + JWT secrets, frontend Deployment/Service; ✅ leader election for background workers

## Track 5 — SDK / IaC (phases S1–S2)

- **S1 (MVP):** ✅ `sdk/typescript`, `sdk/python`
- **S2:** ✅ `docs/openapi.yaml`, `scripts/generate-sdk-clients.sh`, [TERRAFORM_REGISTRY_PUBLISH.md](./TERRAFORM_REGISTRY_PUBLISH.md)

## Suggested order

1. RBAC UI (unblocks enterprise demos)  
2. GHCR prod deploy (unblocks <ephemeral-ip> without 10m compiles)  
3. Grafana embed (daily operator value)  
4. Operator Service/Ingress (install story)  
5. SDKs (integrations)
