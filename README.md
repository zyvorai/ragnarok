# Ragnarok

**The AI-powered VM management platform for Kubernetes.**


## 📖 Feature Guide

**[Ragnarok — Customer Feature Guide](docs/ragnarok-customer-feature-guide.md)** — a complete, customer-facing reference covering all **78 features** across **13 areas**, grounded in the product's actual capabilities. Also available as a print-ready **[PDF](docs/ragnarok-customer-feature-guide.pdf)**.

**[Customer manual (page-by-page)](docs/customer/README.md)** — getting started, admin basics, and a guide for every product surface (PDFs under `docs/customer/pdf/`).

Manage KubeVirt VMs with the simplicity of **VMware vCenter** and the intelligence of **embedded AI ops** — natural language provisioning, autonomous healing, cost optimization, and a unified beautiful interface.

```text
┌──────────────────────────────────────────────────────────────┐
│  Frontend     React dashboard · AI copilot · VM wizards      │
├──────────────────────────────────────────────────────────────┤
│  Backend      Rust API · Postgres · KubeVirt operator        │
├──────────────────────────────────────────────────────────────┤
│  AI           NL provisioning · Healer · Cost optimizer      │
└──────────────────────────────────────────────────────────────┘
```

---

## What works in this beta

Most of Ragnarok works out of the box against any KubeVirt cluster. A few surfaces need
infrastructure this repo doesn't (and can't) bundle — called out here so they read as
intentionally gated, not broken:

| Feature | Needs | Without it |
|---------|-------|------------|
| **VM management, templates, snapshots, networking** | A KubeVirt-enabled cluster | Fully functional |
| **AI copilot (Zyra), NL provisioning, cost/healer heuristics** | Nothing extra — built-in heuristics | Fully functional. Set `OPENAI_API_KEY` (or an OpenAI-compatible endpoint) for LLM-backed answers instead of heuristics |
| **[Confidential computing](docs/CONFIDENTIAL.md)** (SEV-SNP/TDX VMs, attestation, trust scoring) | SEV-SNP or TDX capable nodes | The hub shows a "no confidential-capable nodes detected" banner instead of an empty/broken-looking page |
| **[FluxVM VMs](backend/src/fluxvm/mod.rs)** (disposable QEMU/Cloud Hypervisor/Firecracker VMs) | The sibling FluxVM repo's `fluxvm-kube` operator + `DisposableVm` CRD, installed separately | The hub shows an "operator not detected" banner instead of a silently-stuck `Pending` VM |

---

## Why Ragnarok

| Problem | Ragnarok answer |
|---------|-----------------|
| KubeVirt YAML is error-prone | Template wizards + NL provisioning |
| No vCenter for K8s VMs | Unified dashboard with lifecycle + metrics |
| Cost overruns on GPU/VM fleets | AI cost tracking and optimization |
| Reactive incident response | AI healer detects and remediates |
| Tool sprawl | VM + monitoring + automation in one UI |

---

## Platform at a Glance

| Layer | What's in the repo |
|-------|-------------------|
| **Frontend** | React dashboard — `frontend/` |
| **Backend** | Rust API server — `backend/` |
| **Operator** | KubeVirt controller — `operator/` |
| **Deploy** | Helm, Terraform, Ansible — `charts/`, `terraform/` |
| **AI** | NL ops, healer, cost — `docs/AI_*.md` |
| **E2E** | Playwright tests — `e2e/` |

---

## Quick Start

```bash
git clone https://github.com/zyvorai/ragnarok.git && cd ragnarok

# Helm install (requires KubeVirt cluster)
helm upgrade --install ragnarok ./charts/ragnarok   --namespace ragnarok-system --create-namespace

# Or local dev
make dev
```

| Scenario | Path |
|----------|------|
| Quickstart | [docs/QUICKSTART.md](docs/QUICKSTART.md) |
| Architecture | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| AI features | [docs/AI_NL.md](docs/AI_NL.md) |
| Production | [docs/PRODUCTION.md](docs/PRODUCTION.md) |
| **OIDC / SSO** | [docs/OIDC.md](docs/OIDC.md) |
| Helm | [docs/HELM.md](docs/HELM.md) |
| Licensing & trial | [docs/LICENSING.md](docs/LICENSING.md) |

Evaluation uses a signed `trial.token` (Ed25519 JWT) — see
[docs/LICENSING.md](docs/LICENSING.md). Place the token beside the binary or set:

```bash
# bare binary / Docker
export RAGNAROK_TRIAL_TOKEN="<jwt from sales@zyvor.dev>"
# or legacy alias:
export RAGNAROK_LICENSE_KEY="<jwt>"

# Helm
helm upgrade --install ragnarok ./charts/ragnarok \
  --namespace ragnarok-system --create-namespace \
  --set license.key="<jwt from sales@zyvor.dev>"
```

---

## Documentation

| Goal | Document |
|------|----------|
| Docs index | [docs/README.md](docs/README.md) |
| OIDC / SSO | [docs/OIDC.md](docs/OIDC.md) |
| Customer manual | [docs/customer/README.md](docs/customer/README.md) |
| User stories | [docs/USER_STORIES.md](docs/USER_STORIES.md) |
| User guide | [docs/USER_GUIDE.md](docs/USER_GUIDE.md) |
| API reference | [docs/API_REFERENCE.md](docs/API_REFERENCE.md) |
| Licensing & trial | [docs/LICENSING.md](docs/LICENSING.md) |

## Zyvor Platform Stack

| Product | Role |
|---------|------|
| **hypercluster** | Bare-metal Kubernetes bootstrap |
| **machina** | Physical hypervisor OS (libvirt/KVM) |
| **zeus-os** | Cloud / KubeVirt control plane |
| **hermes** | Application layer for Kubernetes |
| **forge** | AI infrastructure on Kubernetes |
| **transiva / h2kvm** | Multi-cloud VM migration |
| **guestkit** | Offline VM migration assurance |
| **packetwolf** | Kernel-native network intelligence |
| **Axiom** | Universal runtime portability |
| **Veyron** | KubeVirt VM command center |
| **IronWolf** | Metal3 bare-metal automation |
| **zyvor-fabric** | systemd-native private cloud |

→ [zyvor.dev](https://zyvor.dev)

---

## Development

See project docs for CI, testing, and contribution guidelines. Historical build summaries in the repo root are snapshots — **`docs/` and this README are authoritative.**

---

## License

Source-available under the [Zyvor Production Licence v2.0](LICENSE) (SPDX `LicenseRef-Zyvor-Production-2.0`). Copyright © 2026 Zyvor AI Labs Private Limited.

**Free, with no order** ([Ragnarok Free Use Addendum](FREE-USE-ADDENDUM.md)): evaluate on any number of nodes for 60 days (no production use), or run up to 3 nodes, production included. Other use needs a paid Order.

Commercial subscriptions and support: see [docs/SUBSCRIPTION-MODEL.md](docs/SUBSCRIPTION-MODEL.md).
