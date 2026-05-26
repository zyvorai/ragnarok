# SPIRE workload identity for Ragnarok confidential fabric

Deploy SPIRE to issue SPIFFE SVIDs for confidential workloads. Ragnarok reads the agent socket and surfaces SPIFFE IDs in trust scores.

## Quick install (lab)

```bash
# Helm (SPIRE official chart)
helm repo add spiffe https://spiffe.github.io/helm-charts-hardened/
helm install spire spiffe/spire \
  --namespace spire --create-namespace \
  --set spire-server.enabled=true \
  --set spire-agent.enabled=true
```

## Ragnarok configuration

| Variable | Purpose |
|----------|---------|
| `RAGNAROK_SPIRE_ENABLED` | `1` to use SPIRE-backed SPIFFE IDs |
| `SPIRE_AGENT_SOCKET` | Agent socket (default `/run/spire/sockets/agent.sock`) |
| `SPIRE_TRUST_DOMAIN` | Trust domain (default `ragnarok.zyvor.dev`) |
| `RAGNAROK_SPIFFE_ID_<WORKLOAD>` | Per-VM SPIFFE ID override when agent is local to API |

## API

- `GET /api/v1/confidential/spire/status` — agent socket reachability and config
- Trust scores include `spiffe_id` when SPIRE is enabled

## Federation (optional)

Set `RAGNAROK_SPIRE_FEDERATION=1` when federating with Aether trust domain bundles.
