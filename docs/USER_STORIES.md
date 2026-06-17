# ragnarok User Stories

**Product:** AI-powered VM management on Kubernetes

Cross-reference: [Documentation index](README.md) · [Main README](../README.md)

## Personas

| Persona | Name | Focus |
|---------|------|-------|
| VM Admin | Alex | Provision and manage KubeVirt VMs |
| AI Ops | Morgan | Natural language VM operations |
| FinOps | Jordan | Cost tracking and optimization |

---

### Story 1 — Provision VM via UI

**As Alex** (VM Admin), I want create vm from template without raw yaml, **so that** I deliver reliable outcomes.

| Criterion | Notes |
|-----------|-------|
| Core capability | frontend, KubeVirt operator |

---

### Story 2 — AI natural language ops

**As Morgan** (AI Ops), I want describe desired state in plain language, **so that** I deliver reliable outcomes.

| Criterion | Notes |
|-----------|-------|
| Core capability | docs/AI_NL.md, Zeus integration |

---

### Story 3 — Track VM costs

**As Jordan** (FinOps), I want see per-vm and team cost rollups, **so that** I deliver reliable outcomes.

| Criterion | Notes |
|-----------|-------|
| Core capability | docs/AI_COST.md |

---

### Story 4 — Autonomous healing

**As Morgan** (AI Ops), I want ai healer detects and remediates vm issues, **so that** I deliver reliable outcomes.

| Criterion | Notes |
|-----------|-------|
| Core capability | docs/AI_HEALER.md |

---

### Story 5 — Deploy with Helm

**As Alex** (VM Admin), I want production install with postgres ha, **so that** I deliver reliable outcomes.

| Criterion | Notes |
|-----------|-------|
| Core capability | docs/HELM.md, docs/PRODUCTION.md |

---

## Validation

Map each story to smoke tests, CI jobs, or manual lab steps before marking production-ready.
