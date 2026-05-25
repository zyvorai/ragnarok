# Five-track product plan (post-login UX)

Execution plan for the five major feature tracks after auth/login polish. Language/i18n is out of scope here.

| Track | Goal | MVP (done / next) |
|-------|------|-------------------|
| **1 — RBAC** | Enterprise roles & UI | Permission matrix API + `/roles` page; gate destructive UI with `hasPermission` |
| **2 — Production** | Repeatable prod deploy | GHCR images, Postgres HA overlay, runbooks, `USE_GHCR_IMAGES` remote deploy |
| **3 — Monitoring** | In-app observability | Grafana embed panel on Observability; Prometheus links from overview |
| **4 — Operator** | Day-2 install | Service + optional Ingress from `RagnarokInstance` spec; status phase |
| **5 — SDK / IaC** | Integrations | TypeScript + Python minimal clients; Terraform registry publish guide |

## Track 1 — RBAC (phases R1–R3)

- **R1 (MVP):** `GET /api/v1/rbac/matrix`, Roles & Permissions UI, docs sync with `PERMISSIONS.md`
- **R2:** Namespace-scoped grants on users (`allowed_namespaces` enforcement audit)
- **R3:** Custom roles stored in DB + policy editor

## Track 2 — Production (phases P1–P3)

- **P1 (MVP):** [PRODUCTION_GHCR_POSTGRES.md](./PRODUCTION_GHCR_POSTGRES.md), `USE_GHCR_IMAGES=1` on `deploy-all-remote.sh`
- **P2:** ExternalSecrets, Cilium/NetPol validation checklist, upgrade runbook
- **P3:** HA Postgres (replicas + PDB), performance tuning guide

## Track 3 — Monitoring (phases M1–M2)

- **M1 (MVP):** `GrafanaPanel` on `/observability` when `grafana_url` is set
- **M2:** Curated built-in dashboards (VM CPU/memory, cluster capacity) without external Grafana

## Track 4 — Operator (phases O1–O2)

- **O1 (MVP):** Reconcile ClusterIP Service; Ingress when `spec.ingressHost` set
- **O2:** Secret for `databaseUrl`, leader election, status conditions

## Track 5 — SDK / IaC (phases S1–S2)

- **S1 (MVP):** `sdk/typescript`, `sdk/python` thin REST clients
- **S2:** Terraform Registry publish ([terraform/provider/ragnarok/REGISTRY.md](../terraform/provider/ragnarok/REGISTRY.md)), Go client stub

## Suggested order

1. RBAC UI (unblocks enterprise demos)  
2. GHCR prod deploy (unblocks 212.8.252.194 without 10m compiles)  
3. Grafana embed (daily operator value)  
4. Operator Service/Ingress (install story)  
5. SDKs (integrations)
