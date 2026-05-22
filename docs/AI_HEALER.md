# Auto-Healer

Rule-based remediation for common VM issues (restart, scale hints).

## API

- `GET /api/v1/ai/healing/policies`
- `POST /api/v1/ai/healing/run` — scan and apply policies

## Policies

Configured in `AutoHealer`: auto-restart, retry limits, optional scale suggestions based on metrics thresholds.

## Requirements

- Prometheus metrics for CPU/memory detection
- KubeVirt API access for restart operations

This is **not** reinforcement learning; see long-term roadmap for ML-based healing.
