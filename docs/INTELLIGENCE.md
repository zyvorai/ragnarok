# Ragnarok Intelligence Engine

Operational intelligence layer: **collectors gather facts**, **engines rank hypotheses**, **optional LLM synthesizes narrative only**.

## Honesty labels

| Label | Meaning |
|-------|---------|
| `learned` | Per-VM baseline from `intelligence_baselines` |
| `correlated` | Multi-signal correlation (RCA, incidents, graph) |
| `heuristic` | Rule/threshold engine |
| `llm_assisted` | OpenAI narrative only; hypotheses unchanged |

## API (`/api/v1/intelligence`)

| Method | Path | Description |
|--------|------|-------------|
| POST | `/copilot/ask` | Ops Copilot — ranked hypotheses + explainable actions |
| GET | `/incidents/{id}/graph` | Incident correlation graph (cached) |
| GET | `/forecast/cluster` | Cluster exhaustion forecast |
| GET | `/migrations/{vm_id}/risk` | Live migration risk assessment |
| GET | `/recommendations/{vm_id}` | Unified explainable recommendations |
| GET | `/anomalies` | Batch anomalies (`?vm_names=a,b`) |
| POST | `/placement/score` | Node placement scores (advisory) |
| POST | `/drift/{vm_id}/plan` | Drift remediation plan (no auto-apply) |
| POST | `/twin/simulate` | VM performance what-if simulation |
| GET | `/federation/summary` | Multi-cluster summary |
| GET | `/capacity/marketplace` | Runtime pool capacity marketplace (advisory) |
| GET | `/self-tuning/status` | Self-tuning signals and recommendations |
| GET | `/features/{feature}` | Feature status (marketplace, self-tuning, fabric) |

Legacy `/api/v1/ai/*` remains for backward compatibility.

Zeus AI assistant: see [ZEUS.md](./ZEUS.md). `/intelligence/copilot/ask` remains; prefer `/zeus/ask`.

## gRPC gateway (platform v5)

Native gRPC complements the REST API for automation clients. Proto definition: [`backend/proto/platform.proto`](../backend/proto/platform.proto).

| Env | Default | Description |
|-----|---------|-------------|
| `RAGNAROK_GRPC_ENABLED` | `0` | Set `1` to start tonic server |
| `RAGNAROK_GRPC_LISTEN` | `0.0.0.0:50051` | Bind address |
| `RAGNAROK_GRPC_AUTH_TOKEN` | *(optional)* | Bearer token required when set |

Kubernetes: apply overlay `k8s/overlays/grpc` for enabled gRPC + `ragnarok-grpc` ClusterIP service (`k8s/base/backend-grpc-service.yaml`).

REST status: `GET /api/v1/platform/v5/api-unification/grpc`

## Configuration

- `OPENAI_API_KEY` — optional; enables Copilot narrative synthesis and NLP LLM path
- `OPENAI_BASE_URL`, `OPENAI_MODEL` — optional OpenAI-compatible endpoints

## Architecture

```
collectors/ → RootCause, Metrics, Migrations, Events
engines/    → hypothesis, forecast, migration_risk, incident_graph, placement, drift, remediation, digital_twin, federation
copilot/    → scope parse + orchestrator
store/      → baselines, graph snapshots, copilot sessions (Postgres/SQLite migration 012)
```

## Autonomy

Remediation policy: `off | suggest | auto_low_risk` (Admin only for `auto_low_risk`). Baseline worker runs hourly on leader pod.

## UI

- `/intelligence` — Intelligence hub (redirect from `/ai`)
- VM Detail → Copilot tab, migration risk card
- Incidents → correlation graph + contextual Copilot
