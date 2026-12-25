# Ragnarok

**The AI-powered VM management platform for Kubernetes.**

Manage KubeVirt VMs from one dashboard and API: create them from templates or natural-language requests, run their lifecycle, snapshots and networking, and track cost. It is for teams that run VMs on Kubernetes and do not want to hand-write KubeVirt YAML.

**Status: beta.** You need a Kubernetes cluster with KubeVirt. To try it, see [Quick start](#quick-start); what each part needs, and what is only partly there, is listed below.

```text
┌──────────────────────────────────────────────────────────────┐
│  Frontend     React dashboard · AI copilot · VM wizards      │
├──────────────────────────────────────────────────────────────┤
│  Backend      Rust API · Postgres or SQLite · KubeVirt       │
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


The AI healer checks and repairs one VM when you call its API; it does not watch the fleet on its own. Many of the numbered "phase" endpoints in [`backend/src/ecosystem/`](backend/src/ecosystem/) return fixed sample data, so do not read them as working features.

---

## Quick Start

Needs Kubernetes 1.28+ with KubeVirt, `kubectl` and Helm 3.

```bash
git clone https://github.com/zyvorai/ragnarok.git && cd ragnarok
helm dependency update ./charts/ragnarok
helm upgrade --install ragnarok ./charts/ragnarok \
  --namespace ragnarok-system --create-namespace \
  --set postgresql.auth.password="$(openssl rand -hex 16)"

kubectl port-forward -n ragnarok-system svc/ragnarok-frontend 3000:80   # http://localhost:3000
```

More options are in [docs/QUICKSTART.md](docs/QUICKSTART.md). To run the backend and frontend from source instead, follow [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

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
| Feature guide | [Markdown](docs/ragnarok-customer-feature-guide.md) · [PDF](docs/ragnarok-customer-feature-guide.pdf) |
| Customer manual, page by page | [docs/customer/README.md](docs/customer/README.md) |
| User guide and user stories | [docs/USER_GUIDE.md](docs/USER_GUIDE.md) · [docs/USER_STORIES.md](docs/USER_STORIES.md) |
| API reference | [docs/API_REFERENCE.md](docs/API_REFERENCE.md) |
| Architecture | [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) |
| AI features | [docs/AI_NL.md](docs/AI_NL.md) |
| Helm and production | [docs/HELM.md](docs/HELM.md) · [docs/PRODUCTION.md](docs/PRODUCTION.md) |
| OIDC / SSO | [docs/OIDC.md](docs/OIDC.md) |
| Licensing & trial | [docs/LICENSING.md](docs/LICENSING.md) |

The historical build summaries in the repository root are snapshots; `docs/` and this README are authoritative. Other Zyvor products are listed at [zyvor.dev](https://zyvor.dev).

---

## Licence

**Free** on up to 3 nodes for your own use, production included.\
**Free to evaluate** for 60 days on any number of nodes (not for production).\
**Anything else** needs a paid order: [pricing](https://zyvor.dev/pricing) · sales@zyvor.dev

Source-available under the [Zyvor Production Licence v2.0](LICENSE) with the
[Free Use Addendum](FREE-USE-ADDENDUM.md). Those files are the terms; this is a summary.
Earlier releases keep the licence they shipped with.
