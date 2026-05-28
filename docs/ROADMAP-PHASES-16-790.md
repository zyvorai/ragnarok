# Roadmap phases 16–790

Strategic execution catalog (775 phases). Live status: `GET /api/v1/platform/phases`.

> **Canonical doc:** extends [ROADMAP-PHASES-16-740.md](./ROADMAP-PHASES-16-740.md).

| Status | Meaning |
|--------|---------|
| **shipped** | API + docs + (usually) UI |
| **scaffold** | Working stub or dev tooling; full feature in later phase |
| **planned** | Catalog entry only; not yet implemented |

## Summary

| Range | Theme | Shipped | Notes |
|-------|-------|---------|-------|
| 16–740 | v1–v5 catalog | 725 | See ROADMAP-PHASES-16-740 |
| 741–790 | v6 platform (50 phases) | 50 | Registry catalog + activation logging |

## Full vertical slices (end-to-end)

| Range | Theme | Module |
|-------|-------|--------|
| 571–580 | Finance trading | `finance_trading.rs` |
| 611–620 | Energy grid | `energy_grid.rs` |
| 691–700 | Agentic platform | `agentic_platform.rs` |
| 701–710 | API unification | `api_unification.rs` — GraphQL gateway + gRPC status |
| 721–730 | Autonomous ops | `autonomous_ops.rs` — executable VM restart/start/stop |
| 731–740 | Platform meta v5 | `platform_meta_v5.rs` — roadmap votes + changelog |

## Aggregated APIs (v6)

- `GET /platform/ecosystem/v6` — snapshot of phases 741–790
- `GET /platform/v6/phases?from=741&to=750` — batch phase payloads
- `GET /platform/v6/phases/{id}` — single phase advisory
- `POST /platform/v6/phases/{id}/activate` — log phase activation

## Aggregated APIs (v5 verticals added in audit)

- `POST /platform/v5/api-unification/graphql` — GraphQL query executor
- `GET /platform/v5/api-unification/schema` — GraphQL schema
- `GET /platform/v5/api-unification/grpc` — gRPC gateway status
- `POST /platform/v5/autonomous-ops/execute` — execute low-risk remediation
- `GET /platform/v5/platform-meta/votes` — roadmap votes (741–790)
- `GET /platform/v5/platform-meta/changelog` — platform changelog

## Aggregated APIs (v4 vertical)

- `GET /platform/v4/finance-trading/snapshot` — finance trading vertical (571–580)
- `GET /platform/v4/finance-trading/desks` — trading desk inventory
- `POST /platform/v4/finance-trading/ticks` — record market tick

## Tooling

- `node scripts/generate-typescript-sdk.mjs` — generates `sdk/typescript/generated-client.ts`
- `./scripts/publish-terraform-provider.sh [version]` — build + registry publish checklist

## Phases 741–790 (Platform v6)

Five themes × 10 capabilities (registry):

1. **741–750** quantum-edge-v6
2. **751–760** neural-fabric-v6
3. **761–770** interplanetary-net
4. **771–780** cognitive-ops-v6
5. **781–790** platform-v6-meta

Migration: `022_phase741_790.sql`

## Environment

| Variable | Purpose |
|----------|---------|
| `RAGNAROK_AUTONOMY_POLICY` | `off`, `suggest`, or `auto_low_risk` for autonomous ops |
| `RAGNAROK_GRPC_ENABLED` | Enable native gRPC gateway (default off) |
| `RAGNAROK_GRPC_LISTEN` | gRPC listen address (default `0.0.0.0:50051`) |
