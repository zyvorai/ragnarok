# Cost Optimizer

Heuristic cost analysis and rightsizing suggestions.

## API

- `GET /api/v1/ai/cost/summary`
- `GET /api/v1/ai/cost/recommendations`

## Behavior

Estimates cost from CPU/memory allocation and usage patterns. Trend lines may use **simulated growth** when historical billing data is unavailable.

## Recommendations

Surfaces idle or oversized VMs; does not automatically change resources unless combined with other automation you configure.

For production FinOps, integrate your cloud billing exports separately.
