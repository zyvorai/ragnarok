# Ragnarok Confidential VMs

Ragnarok ships confidential VM support in the **`ragnarok` binary + `frontend/dist`** bundle (Zyvor type A). Aether remains the universal placement control plane; both products share the same confidential API contract.

## Features

| Capability | Ragnarok API | UI |
|------------|--------------|-----|
| SEV-SNP / TDX KubeVirt VMs | `POST /vms` with `confidential` | Create VM wizard |
| Fleet confidential hub | `/confidential` page | TEE inventory, trust, sovereign, images |
| TEE host capabilities | `GET /confidential/capabilities` | Confidential hub |
| Composite mode | `GET /confidential/composite/status` | Login + hub banner |

Cross-repo cluster E2E (deploy, placement, migrate): Aether [`CONFIDENTIAL-CLUSTER-E2E.md`](../Aether/docs/guides/security/CONFIDENTIAL-CLUSTER-E2E.md) and `scripts/confidential-cluster-e2e.sh`.
| Attestation verify / status / explain | `/confidential/attestation/*` | VM Overview card |
| Guest report ingest | `POST /vms/{id}/attestation` | — |
| Measured image sign | `POST /confidential/images/sign` | `rgn confidential image-sign` |
| Trust score | `GET /confidential/trust-score/{id}` | VM Overview + hub |
| Fleet trust scores | `GET /confidential/trust-scores` | Confidential hub |
| Attest-gated secrets | `POST /confidential/secrets/release` | VM attestation card |
| Measured image catalog | `GET /confidential/images` | Confidential hub |
| GuestKit offline inspect | `POST /confidential/guestkit/inspect` | Create VM policy hint |
| Sovereign mode status | `GET /confidential/sovereign/status` | Confidential hub |
| Attested migration gate | Pre-migrate hook in `migrate_vm_to` | Migration intelligence card |
| Unified preflight | `POST /confidential/preflight` | Create VM wizard |
| AI trust enforce | `POST /confidential/trust/enforce` | VM attestation + hub quarantine list |
| SPIRE status | `GET /confidential/spire/status` | Confidential hub |
| Trust quarantine fleet | `GET /confidential/trust/quarantine` | Confidential hub |
| GPU TEE runtime | `kata-clh-gpu-snp` in capabilities | Hub + `deploy/confidential/kata-clh-gpu/` |
| Trust-aware placement | `POST /intelligence/placement/confidential` | VM create wizard advisory card |
| Trust policy gate | `RAGNAROK_TRUST_POLICY` env | VM create rejection |

## Phase 2 — Attested migration

Live migrations for confidential VMs are gated in `migrate_vm_to`:

- Target node must advertise matching TEE labels (SNP/TDX)
- Attestation must pass when `attestation.required`
- Composite trust score must be ≥ 60%
- `RAGNAROK_TRUST_POLICY` is evaluated before migrate

Migration risk assessment surfaces confidential blockers in the UI.

## Phase 4 — production cluster install

| Step | Script |
|------|--------|
| Kata + CoCo | `./scripts/install-confidential-kata.sh` |
| SPIRE | `./scripts/install-confidential-spire.sh` |
| Both | `./scripts/install-confidential-fabric.sh` |
| Enable API | `./scripts/enable-confidential-production.sh --spire` (CSI socket) |
| E2E smoke | `API_BASE=... SPIRE_EXPECT_AGENT=1 ./scripts/confidential-fabric-e2e.sh` |
| Composite lab | `./scripts/deploy-composite-fabric-remote.sh <host> <user>` |

Set `ENABLE_CONFIDENTIAL_PRODUCTION=1` on composite deploy to patch `RAGNAROK_SPIRE_ENABLED` on the backend.

## Feature status API

Honest status via `GET /api/v1/intelligence/features/{feature}`:

| Feature | Status |
|---------|--------|
| `spiffe` | **Available** — `./scripts/install-confidential-spire.sh` |
| `gpu-snp` | **Available** — `install-confidential-kata.sh --gpu` |
| `kata-helm` | **Available** — CoCo + Zyvor RuntimeClasses |
| `composite-fabric` | **Available** — Kata + SPIRE install scripts |
| `side-channel` | **Available** — trust composite scoring (debug, SMT, measured boot, isolation) |
| `ai-trust-engine` | **Available** — `RAGNAROK_TRUST_ENFORCE` + `POST /confidential/trust/enforce` |
| `unified-preflight` | **Available** — `POST /confidential/preflight` (GuestKit + policy) |

## Out of scope

**hyper2kvm** is not integrated into the confidential fabric. Live migration uses KubeVirt + Ragnarok attestation gates only. hyper2kvm remains a separate product in the Zyvor bundle policy.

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
    "apiVersion": "v1",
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
| `RAGNAROK_TRUST_ENFORCE` | `1` — auto quarantine/revoke on trust evaluate + attestation fail |
| `RAGNAROK_SPIRE_ENABLED` | `1` — SPIRE-backed SPIFFE IDs in trust scores |
| `SPIRE_AGENT_SOCKET` | SPIRE agent socket path |
| `RAGNAROK_DATA_DIR` | Attestation + image catalog state (default `/var/lib/ragnarok`) |
| `RAGNAROK_TEE_SNP` | Dev: simulate SNP on non-TEE hosts |
| `RAGNAROK_REGION_LOCK` | Sovereign region pinning |
| `RAGNAROK_OFFLINE_ATTESTATION` | Air-gapped attestation mode |
| `AETHER_URL` | Composite: ping Aether health |
| `AETHER_DASHBOARD_URL` | Composite: link to Aether dashboard |
| `RAGNAROK_TRUST_POLICY` | JSON trust policy enforced on VM create |

## Composite with Aether

1. **Ragnarok** — VM lifecycle, attestation service, fleet hub UI, measured images, intelligence.
2. **Aether** — workload spec `confidential:` block, Kata/CLH runtime classes, migration, copilot.

Point Aether at Ragnarok APIs (`RAGNAROK_URL`) or run both on the same cluster with shared `RAGNAROK_DATA_DIR` for attestation state.

See [RAGNAROK-AETHER-FABRIC.md](./RAGNAROK-AETHER-FABRIC.md) for product narrative and composite diagram.

### CLI (`rgn`)

```bash
rgn confidential capabilities
rgn confidential explain my-vm
rgn confidential image-sign --name ubuntu --path ./disk.qcow2
```

## Kata / Cloud Hypervisor (Aether)

## Kata / Confidential Containers (Helm)

Install on the cluster (lab, customer, or bundle extract):

```bash
./scripts/install-confidential-kata.sh
```

This installs the official [Confidential Containers Helm chart](https://github.com/confidential-containers/charts) (`coco` in `coco-system`) and Zyvor RuntimeClasses from `charts/zyvor-confidential-kata/` (`kata-clh-snp`, `kata-clh-tdx`). Handlers default to `kata-qemu-*` shims from the CoCo chart; override in `values.yaml` when Cloud Hypervisor shims are registered.

Customer tarballs ship `scripts/install-confidential-kata.sh`, the chart, and `deploy/confidential/`. See [deploy/confidential/README.md](../deploy/confidential/README.md).

Composite deploy (Aether + hub link):

```bash
./scripts/deploy-composite-fabric-remote.sh <host> <user>
```

Legacy static manifests remain under Aether `deploy/confidential/kata-clh/` for reference; prefer the Helm path above.

Ragnarok hub displays cluster TEE inventory from node labels; Kata runtime selection is configured in Aether.

## Runtime pools and security profiles

Install pool CRD + defaults:

```bash
./scripts/install-confidential-runtime-pools.sh
```

| API | Purpose |
|-----|---------|
| `GET /confidential/runtime-pools` | Pool inventory + node membership |
| `GET /confidential/security-profiles` | Tenant-facing profile catalog |
| `POST /confidential/security-profiles/resolve` | Resolve profile → pool + confidential spec |
| `POST /confidential/scheduler/admit` | Placement enforcement (webhook helper) |
| `GET /confidential/fabric/readiness` | CoCo / SPIRE / Aether / pool readiness |
| `POST /confidential/kata/workloads` | Create Kata pod on a runtime pool |
| `GET /confidential/kata/workloads` | List Kata-labeled pods |
| `DELETE /confidential/kata/workloads/{ns}/{name}` | Delete Kata workload |
| `GET /confidential/kata/catalog` | Kata feature matrix (hypervisors, storage, networking) |
| `GET /confidential/kata/inventory` | Live RuntimeClasses + cluster Kata pods |
| `GET /confidential/kata/preflight` | KVM / CoCo / RuntimeClass readiness |

See [KATA-INTEGRATION-PLAN.md](./KATA-INTEGRATION-PLAN.md) for the full Kata Containers roadmap.

| `GET /confidential/platform/summary` | Single-pane platform health rollup |
| `GET /confidential/hub/bundle` | Everything the Confidential Hub page needs in one response (capabilities, trust scores, sovereign, images, pools, readiness, platform summary, firmware, GPU quota, Kata catalog/inventory/preflight/templates, fabric feature status, monitoring dashboards, trust domains, audit, SPIRE, quarantine, composite status) — replaces ~24 individual round trips with one |
| `POST /confidential/trust-policy/validate` | Dry-run trust policy JSON against a VM spec |

See [SECURITY-PROFILES.md](./SECURITY-PROFILES.md).

## Secret release (attest-gated)

On `POST /confidential/attestation/verify` with verdict **pass**, the secret broker releases pending secrets for the VM (`SecretBrokerProvider::Vault`). Failed attestation revokes pending releases and may trigger trust enforce when `RAGNAROK_TRUST_ENFORCE=1`.

Check status: `GET /confidential/secrets/{vm_id}/status`.

Production path: pair with Vault or External Secrets Operator; store release policy in workload `confidential.secrets`.

## SPIRE federation

1. Install SPIRE on Ragnarok and Aether clusters (`./scripts/install-confidential-spire.sh`).
2. Exchange trust bundle PEMs between trust domains.
3. Set `RAGNAROK_SPIRE_FEDERATION=1` on Ragnarok backend when Aether bundle is mounted.
4. Verify SPIFFE IDs on `/confidential` trust table and `GET /confidential/spire/status`.

See [deploy/confidential/spire/README.md](../deploy/confidential/spire/README.md).

## Governance

| API | Purpose |
|-----|---------|
| `GET/POST /governance/trust-domains` | Namespace → allowed runtime pools |
| `GET /governance/confidential-audit` | Profile/pool/VM audit trail |

## Packaging

Customer tarballs include only `ragnarok` + `frontend/dist` (no source). See [CLIENT_BUNDLE_POLICY.md](https://github.com/zyvor/Aether/blob/main/docs/CLIENT_BUNDLE_POLICY.md) in the Aether repo.
