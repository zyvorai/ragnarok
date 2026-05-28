# Kata Containers integration plan

Based on the official [Kata Containers documentation](https://kata-containers.github.io/kata-containers/) and [Confidential Containers](https://confidentialcontainers.org/) runtime classes. Maps every major Kata capability to Ragnarok implementation status.

## How Kata fits Ragnarok

| Layer | Kata | Ragnarok today |
|-------|------|----------------|
| CRI | containerd shimv2 → VM per pod | CoCo Helm + RuntimeClasses via `install-confidential-kata.sh` |
| Confidential | `kata-qemu-snp/tdx/sev`, GPU variants | Zyvor aliases `kata-clh-*` → CoCo handlers |
| Control plane | RuntimeClass + pod annotations | RuntimePool CRD, Kata workload API, trust domains |
| Trust | Init-data, agent policy, attestation | Ragnarok attestation + SPIRE + trust policy |

## Feature matrix (from Kata docs)

### Core architecture — [Architecture](https://kata-containers.github.io/kata-containers/design/architecture/)

| Feature | Kata capability | Ragnarok status | Target |
|---------|-----------------|-----------------|--------|
| Shim v2 | Single shim per pod, gRPC lifecycle | Shipped (CoCo install) | — |
| OCI / CRI | containerd + Kubernetes RuntimeClass | Shipped | — |
| Multi-container per VM | Sandbox + container annotations | Partial (API creates single-container pods) | K2 |
| kata-agent | ttRPC in guest | Shipped (CoCo bundle) | — |
| Guest kernel + image | osbuilder initrd/rootfs | Shipped (CoCo) | Custom guest image picker K4 |
| DAX / NVDIMM rootfs | PMEM guest root | Shipped (hypervisor default) | Expose in catalog API K1 ✅ |

### Hypervisors — [Virtualization](https://kata-containers.github.io/kata-containers/design/virtualization/)

| Hypervisor | Use case | Ragnarok status | Phase |
|------------|----------|-----------------|-------|
| **Dragonball** (default VMM) | High density, fast startup | Planned | K5 |
| **QEMU/KVM** | Production, VFIO, multi-arch, TEE | **Shipped** (CoCo `kata-qemu-*`) | — |
| **Cloud Hypervisor** | Seccomp, resize, cloud-native | **Shipped** (`kata-clh-*` aliases) | — |
| **Firecracker** | Serverless, minimal surface | Planned | K6 |
| kata-manager switch | `-L` / `-S` hypervisor | Planned (ops doc only) | K7 |

### Storage — [Storage](https://kata-containers.github.io/kata-containers/design/architecture/storage/)

| Feature | Description | Status | Phase |
|---------|-------------|--------|-------|
| virtio-fs | Default overlay rootfs + virtiofsd | Shipped | — |
| virtio-scsi | Block graph driver | Shipped | — |
| devicemapper direct block | Best I/O, `/dev/vda` root | Partial (doc only) | K8 |
| Storage hotplug | Block add/remove after boot | Planned | K9 |

### Networking — [Networking](https://kata-containers.github.io/kata-containers/design/architecture/networking/)

| Feature | Description | Status | Phase |
|---------|-------------|--------|-------|
| TC-filter veth↔tap | Default CNI path | Shipped | — |
| MACVTAP | Legacy mode | Partial | K10 |
| CNI / CNM | Standard plugins | Shipped | — |
| Network hotplug | Guest NIC/route APIs | Planned | K11 |

### Kubernetes — [Kubernetes support](https://kata-containers.github.io/kata-containers/design/architecture/kubernetes/)

| Feature | Description | Status | Phase |
|---------|-------------|--------|-------|
| RuntimeClass | `spec.runtimeClassName` | **Shipped** | — |
| Sandbox vs container type | CRI-O annotations | Partial (catalog docs) | K2 |
| Mix runc + Kata | RuntimeClass per pod | Shipped | — |

### Confidential / TEE (CoCo + Kata)

| RuntimeClass | TEE | Ragnarok pool | Status |
|--------------|-----|---------------|--------|
| `kata-qemu-snp` / `kata-clh-snp` | AMD SEV-SNP | `pool-standard-confidential-snp` | **Shipped** |
| `kata-qemu-tdx` / `kata-clh-tdx` | Intel TDX | — | **Shipped** (RC) |
| `kata-qemu-sev` | AMD SEV | — | Chart optional |
| `kata-qemu-nvidia-gpu-snp` | SNP + GPU | `pool-ai-gpu-snp` | **Shipped** |
| Init-data + agent policy | genpolicy / Rego | Planned | K12 |
| KBS / simple-kbs secrets | `io.katacontainers.config.*` | Partial (annotations on create) | K12 |
| SNP attestation / firmware measure | sev-snp-measure | Via Ragnarok attestation | K13 |

### Operations & tooling

| Tool | Purpose | Ragnarok status | Phase |
|------|---------|-----------------|-------|
| kata-deploy Helm | Preferred K8s install | **Shipped** (`install-confidential-kata.sh`) | — |
| kata-runtime exec | Debug VM root | Planned (runbook) | K14 |
| kata-runtime policy set | Agent API lockdown | Planned | K12 |
| kata-collect-data.sh | Diagnostics bundle | Planned (hub export) | K15 |
| Tracing | OpenTelemetry across shim/agent | Planned | K16 |

## Ragnarok APIs (this release)

| Endpoint | Purpose |
|----------|---------|
| `GET /confidential/kata/catalog` | Full feature matrix from Kata docs |
| `GET /confidential/kata/inventory` | Live RuntimeClasses + Kata pods |
| `GET /confidential/kata/preflight` | KVM, CoCo, RuntimeClass readiness |
| `GET /confidential/kata/workloads` | List Kata-labeled pods |
| `POST /confidential/kata/workloads` | Create pod (pool + optional annotations) |
| `DELETE /confidential/kata/workloads/{ns}/{name}` | Delete workload |

UI: **Confidential hub** → **Kata Containers** card (inventory + hypervisor matrix).

## Implementation phases (K1–K16)

| Phase | Deliverable | Priority |
|-------|-------------|----------|
| **K1** ✅ | Catalog + inventory + preflight APIs + hub UI | Done |
| **K2** | Multi-container pods (sandbox + sidecars), annotation helpers | High |
| **K3** | Workload templates (TDX/SNP/GPU manifests from catalog) | High |
| **K4** | Guest image / kernel selector per pool | Medium |
| **K5** | Dragonball RuntimeClass + install path | Medium |
| **K6** | Firecracker RuntimeClass (non-confidential sandbox) | Low |
| **K7** | Hypervisor switch runbook + `kata-manager` integration doc | Low |
| **K8** | devicemapper snapshotter detection + I/O advisory | Medium |
| **K9** | Storage hotplug status in inventory | Low |
| **K10** | MACVTAP network mode toggle (advanced) | Low |
| **K11** | Network hotplug advisory API | Low |
| **K12** | Init-data hash + agent policy UI; KBS annotation wizard | High |
| **K13** | SNP firmware measurement verify in preflight | Medium |
| **K14** | `kata-runtime exec` proxy from hub (admin) | Medium |
| **K15** | Diagnostics export (`kata-collect-data` wrapper) | Medium |
| **K16** | Distributed tracing hooks (SPIRE + Kata trace) | Low |

## Install path (unchanged)

```bash
./scripts/install-confidential-kata.sh          # CoCo + kata-clh-snp/tdx
./scripts/install-confidential-kata.sh --gpu    # + kata-clh-gpu-snp
```

Optional direct CoCo handlers (enable in `charts/zyvor-confidential-kata/values.yaml`):

- `qemuSnp`, `qemuTdx`, `qemuSev`, `qemuGpuSnp`

## Hardware requirements

From Kata install docs:

- Nested virtualization **or** bare metal
- KVM (`/dev/kvm`)
- For confidential: SEV-SNP or TDX capable nodes with correct host kernel/firmware

Preflight: `GET /confidential/kata/preflight`

## References

- [Kata home](https://kata-containers.github.io/kata-containers/)
- [Architecture](https://kata-containers.github.io/kata-containers/design/architecture/)
- [Virtualization / hypervisors](https://kata-containers.github.io/kata-containers/design/virtualization/)
- [Guest assets](https://kata-containers.github.io/kata-containers/design/architecture/guest-assets/)
- [Securing workloads (CoCo)](https://confidentialcontainers.org/docs/getting-started/securing-workloads/)
- [Ragnarok CONFIDENTIAL.md](./CONFIDENTIAL.md)
