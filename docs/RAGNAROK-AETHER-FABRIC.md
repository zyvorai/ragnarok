# Ragnarok + Aether: Confidential Computing Fabric

Ragnarok and Aether form a **composite confidential infrastructure fabric** for Zyvor customers:

| Product | Role |
|---------|------|
| **Ragnarok** | Execution brain — KubeVirt VM lifecycle, fleet hub UI, intelligence, measured images |
| **Aether** | Trust fabric — attestation, identity, Kata/CLH runtime classes, policy gates |

Both share the same `confidential:` workload schema and can share `RAGNAROK_DATA_DIR` for attestation state.

## Architecture

```mermaid
flowchart LR
  Login[Ragnarok Login] --> Hub["/confidential hub"]
  Hub --> API[Ragnarok API]
  VM[VM trust card] --> API
  Intel[Intelligence engines] --> API
  API --> Aether[Aether serve optional]
  API --> KubeVirt[KubeVirt TEE VMs]
  Aether --> Kata[kata-clh-snp/tdx]
```

## Operator surfaces

| Surface | Location |
|---------|----------|
| Login rebrand | Confidential computing hub narrative + composite badge |
| Fleet hub | `/confidential` — TEE inventory, trust scores, sovereign status, images |
| VM detail | Attestation card with trust bars + attest-gated secret status |
| Intelligence | Trust-aware placement (`POST /intelligence/placement/confidential`) and migration risk |
| Composite status | `GET /confidential/composite/status` (public, no secrets) |

## Environment matrix

| Variable | Ragnarok | Aether |
|----------|----------|--------|
| `AETHER_URL` | Ping Aether health for composite badge | — |
| `AETHER_DASHBOARD_URL` | Link from composite banner | Dashboard URL |
| `RAGNAROK_URL` | — | Delegate attestation verify |
| `RAGNAROK_DATA_DIR` | Attestation + image catalog | Shared in composite |
| `RAGNAROK_TRUST_POLICY` | JSON policy on VM create | Same schema on deploy gate |
| `RAGNAROK_OFFLINE_ATTESTATION` | Sovereign hub + login badge | Same |
| `AETHER_KATA_HYPERVISOR` | — | `clh` (default) or `qemu` |

## Trust policy example

```json
{
  "require": ["confidential_compute", "attestation_required", "signed_image", "no_debug"]
}
```

Set via `RAGNAROK_TRUST_POLICY` on both Ragnarok and Aether.

## Kata + Cloud Hypervisor

Aether ships `kata-clh-snp` and `kata-clh-tdx` RuntimeClasses under `deploy/confidential/kata-clh/`. Legacy `kata-qemu-*` remains available.

## Phase roadmap (strategic execution)

| Phase | Focus | Status |
|-------|--------|--------|
| **0** | Lab deploy + composite E2E | Operational |
| **1** | RuntimePool CRD, security profiles, fabric readiness, scheduler admit | **Shipped** — see [SECURITY-PROFILES.md](./SECURITY-PROFILES.md) |
| **2** | Trust UX (risk levels), secret release on attest pass, SPIRE federation docs | Shipped / documented |
| **3** | Trust domains, confidential quotas, audit log | Shipped — `GET /governance/*` |
| **4** | Confidential AI pools | **Shipped** — Kata workload API, GPU pools, operator sync |
| **5** | Sovereign air-gap + regional pool enforcement | **Shipped** — region lock, audit export, SPIRE federation |
| **6** | Production governance & fleet automation | **Shipped** |
| **7** | Capacity marketplace | **Shipped** — `GET /intelligence/capacity/marketplace` |
| **8** | Self-tuning infrastructure | **Shipped** — `GET /intelligence/self-tuning/status` |
| **9** | Built-in monitoring dashboards | **Shipped** — `GET /observability/dashboards` |
| **10** | Operator production hardening | **Shipped** — RagnarokInstance status conditions |
| **11** | Platform health summary | **Shipped** — `GET /confidential/platform/summary` |
| **12** | Security hardening | **Shipped** — trust policy validate API + pool cache |
| **13** | Ansible automation | **Shipped** — `ansible/collections/zyvor/ragnarok` |
| **14** | Performance caches | **Shipped** — fabric probes + TEE inventory TTL caches |
| **15** | v1.0 production docs | **Shipped** — migration, security, PRODUCTION guides |
| **16–65** | v1.1+ ecosystem catalog | **Shipped** (16–30) / **Planned** (31–65) — see [ROADMAP-PHASES-16-65.md](./ROADMAP-PHASES-16-65.md) |

### Positioning

- **Ragnarok:** Confidential infrastructure control plane for Kubernetes, VMs, and AI workloads.
- **Aether:** Workload attestation, identity, and trust orchestration for confidential runtimes.

## Phase 2 complete — prior fabric milestones

| Feature | Status |
|---------|--------|
| Attested migration gate | Shipped — `migration_gate` + migration risk UI |
| Confidential placement card | Shipped — VM create wizard |
| Unified preflight API | Shipped — GuestKit + policy checks (no hyper2kvm) |
| `confidential.apiVersion: v1` | Shipped |
| Settings composite/sovereign | Shipped — read-only panel |
| SPIFFE/SPIRE | **Shipped** — `deploy/confidential/spire/`, `GET /confidential/spire/status` |
| GPU TEE runtime classes | **Shipped** — `kata-clh-gpu-snp` manifests + example |
| AI trust engine | **Shipped** — `RAGNAROK_TRUST_ENFORCE` + `POST /confidential/trust/enforce` |
| Side-channel scoring | Production weights in trust composite |
| Trust domain enforcement | Scheduler admit, webhook, Kata workloads, VM create |
| Confidential audit | Pool CRUD + Kata create logged; NDJSON export in hub |

## Out of scope (confidential fabric)

- **hyper2kvm** — separate Zyvor migration product; not part of Ragnarok + Aether confidential fabric integration
- Monolithic Ragnarok/Aether binary merge (composite model unchanged)

## Documentation

- [CONFIDENTIAL.md](./CONFIDENTIAL.md) — API reference and VM create
- [Aether RAGNAROK-AND-AETHER.md](https://github.com/zyvor/Aether/blob/main/docs/guides/security/RAGNAROK-AND-AETHER.md) — composite bundle policy

## Positioning

> Run AI and Kubernetes workloads in hardware-attested confidential environments anywhere.

Ragnarok **never invents** attestation verdicts in the UI — it displays facts from `/confidential/*` APIs and optional Aether composite status.
