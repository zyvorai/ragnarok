# Ragnarok Confidential VMs

Ragnarok ships confidential VM support in the **`ragnarok` binary + `frontend/dist`** bundle (Zyvor type A). Aether remains the universal placement control plane; both products share the same confidential API contract.

## Features

| Capability | Ragnarok API | UI |
|------------|--------------|-----|
| SEV-SNP / TDX KubeVirt VMs | `POST /vms` with `confidential` | Create VM wizard |
| TEE host capabilities | `GET /confidential/capabilities` | — |
| Attestation verify / status / explain | `/confidential/attestation/*` | VM Overview card |
| Guest report ingest | `POST /vms/{id}/attestation` | — |
| Measured image sign | `POST /confidential/images/sign` | `rgn confidential image-sign` |
| Trust score | `GET /confidential/trust-score/{id}` | VM Overview |
| Attest-gated secrets | `POST /confidential/secrets/release` | — |
| Measured image catalog | `GET /confidential/images` | — |
| GuestKit offline inspect | `POST /confidential/guestkit/inspect` | — |
| Sovereign mode status | `GET /confidential/sovereign/status` | — |

## Create confidential VM

```json
POST /api/v1/vms
{
  "name": "conf-workload",
  "cpu": 4,
  "memory": "8Gi",
  "disk": "50Gi",
  "image": "quay.io/containerdisks/ubuntu:22.04",
  "confidential": {
    "enabled": true,
    "tee": "sev-snp",
    "attestation": { "required": true, "policy": "strict" },
    "isolation": { "vtpm": true, "encryptedState": true, "debugAllowed": false },
    "secrets": { "releasePolicy": "attest-gated", "provider": "vault" }
  }
}
```

KubeVirt receives `domain.launchSecurity`, vTPM, UEFI firmware, and TEE node selectors.

## Environment

| Variable | Purpose |
|----------|---------|
| `RAGNAROK_DATA_DIR` | Attestation + image catalog state (default `/var/lib/ragnarok`) |
| `RAGNAROK_TEE_SNP` | Dev: simulate SNP on non-TEE hosts |
| `RAGNAROK_REGION_LOCK` | Sovereign region pinning |
| `RAGNAROK_OFFLINE_ATTESTATION` | Air-gapped attestation mode |

## Composite with Aether

1. **Ragnarok** — VM lifecycle, attestation service, UI, measured images.
2. **Aether** — workload spec `confidential:` block, fleet placement, migration, copilot.

Point Aether at Ragnarok APIs (`RAGNAROK_URL`) or run both on the same cluster with shared `RAGNAROK_DATA_DIR` for attestation state.

### CLI (`rgn`)

```bash
rgn confidential capabilities
rgn confidential explain my-vm
rgn confidential image-sign --name ubuntu --path ./disk.qcow2
```

## Packaging

Customer tarballs include only `ragnarok` + `frontend/dist` (no source). See [CLIENT_BUNDLE_POLICY.md](https://github.com/zyvor/Aether/blob/main/docs/CLIENT_BUNDLE_POLICY.md) in the Aether repo.
