# Vault + External Secrets Operator — attest-gated secret release

Ragnarok’s secret broker (`POST /confidential/secrets/release`) releases Kubernetes secrets only after attestation passes. In production, wire **HashiCorp Vault** (or compatible) with **External Secrets Operator (ESO)**.

## Prerequisites

- Vault reachable from the cluster
- ESO installed (`external-secrets` namespace)
- Ragnarok backend with confidential APIs enabled

## Install (lab)

```bash
./scripts/install-confidential-vault-eso.sh
```

This applies example manifests under `deploy/confidential/vault-eso/` (dev-mode Vault is **not** for production).

## Flow

1. VM attestation `Pass` → broker marks pending secrets releasable.
2. ESO `ExternalSecret` references Vault path; syncs to a namespaced `Secret`.
3. Workload mounts the synced secret (CSI or env).

## Environment

| Variable | Purpose |
|----------|---------|
| `RAGNAROK_VAULT_ADDR` | Vault API URL for broker status |
| `RAGNAROK_ESO_NAMESPACE` | Where ExternalSecrets live (default `external-secrets`) |

## UI

VM detail → **Confidential attestation** card shows secret release state via `GET /confidential/secrets/{vm_id}/status`.

## See also

- `deploy/confidential/vault-eso/README.md`
- `backend/src/confidential/secrets.rs`
