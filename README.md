<div align="center">

<img src="https://zyvor.dev/img/products/ragnarok-logo.png" alt="Ragnarok" width="80" height="80" onerror="this.style.display='none'"/>

# Ragnarok

### AI-native KubeVirt Management & Confidential Attestation Hub

[![Helm OCI](https://img.shields.io/badge/helm-oci%3A%2F%2Fghcr.io%2Fhypersdk-blue?logo=helm&logoColor=white)](https://github.com/hypersdk/ragnarok)
[![Version](https://img.shields.io/badge/version-0.4.0-blue)](https://github.com/hypersdk/ragnarok)
[![Trial](https://img.shields.io/badge/trial-30%20days%20free-green)](https://zyvor.dev/ragnarok)
[![License](https://img.shields.io/badge/license-proprietary-red)](https://zyvor.dev/contact)
[![Platform](https://img.shields.io/badge/platform-Kubernetes%201.28%2B-326CE5?logo=kubernetes)](https://zyvor.dev/docs/ragnarok)

**[Website](https://zyvor.dev/ragnarok)** · **[Docs](https://zyvor.dev/docs/ragnarok)** · **[Contact Sales](mailto:sales@zyvor.dev)**

</div>

---

## What is Ragnarok?

Ragnarok is an **AI-native operations layer** for KubeVirt — six autonomous AI agents that watch your cluster 24/7, predict resource failures before they happen, heal faults automatically, and slash infrastructure costs by 40% on average.

Built for teams running virtual machines on Kubernetes who are tired of reactive incident response.

---

## Key Numbers

| Metric | Value |
|--------|-------|
| AI agents | **6** purpose-built |
| API endpoints | **65+** REST routes |
| Auto-heal success rate | **91%** |
| Auto-heal response time | **< 500 ms** |
| Average cost reduction | **40%** |
| NLP command accuracy | **95%** |

---

## Six AI Agents, One Platform

| Agent | What it does |
|-------|-------------|
| **WorkloadAnalyst** | Correlates VM events, pod restarts, and resource pressure into root-cause reports |
| **ResourceOracle** | ML-based CPU/memory/storage forecasting — predicts failures 15 min ahead |
| **FaultHealer** | Autonomous remediation: live-migrate, reschedule, or restart — 91% success |
| **CostOptimizer** | Right-sizes VMs, rebalances pools, identifies idle workloads — 40% avg savings |
| **SecuritySentinel** | Continuous posture scoring, drift detection, SIEM export |
| **PerformanceTuner** | Adaptive scheduling with live feedback — zero-touch QoS |

---

## Confidential Computing

Ragnarok doubles as a **confidential attestation hub** for SEV-SNP and TDX workloads:

- Remote attestation with evidence chain — hardware-rooted trust
- TEE-gated secrets: Vault-compatible, released only on successful attest
- Re-attestation gates on live migration — no blind hops between TEE nodes
- Fleet trust scores across all confidential VMs

---

## Install in 30 Seconds — No Account Required

> The 30-day trial is baked into the binary at build time. No key, no sign-up, no credit card.

**Prerequisites:** Kubernetes 1.28+, KubeVirt installed, Helm 3.8+

```bash
helm install ragnarok oci://ghcr.io/hypersdk/charts/ragnarok \
  --version 0.4.0 \
  --namespace ragnarok-system \
  --create-namespace \
  --set security.jwtSecret="$(openssl rand -base64 32)"
```

```bash
# Wait for startup
kubectl -n ragnarok-system rollout status deployment/ragnarok-backend

# Access the dashboard
open http://$(kubectl get nodes -o jsonpath='{.items[0].status.addresses[0].address}'):30080
```

---

## Apply a Licence Key (after trial)

```bash
# 1. Create a secret with your key
kubectl create secret generic ragnarok-license \
  --from-literal=license.key="<your-key>" \
  -n ragnarok-system

# 2. Upgrade to apply
helm upgrade ragnarok oci://ghcr.io/hypersdk/charts/ragnarok \
  --version 0.4.0 --reuse-values \
  --set license.existingSecret="ragnarok-license" \
  -n ragnarok-system
```

Contact **[sales@zyvor.dev](mailto:sales@zyvor.dev)** — we typically respond within a business day.

---

## Helm Values Reference

```yaml
# values-override.yaml
security:
  jwtSecret: "your-secret-here"

# Optional: enable confidential attestation hub
attestation:
  enabled: true

# Optional: integrate with Veyron (KubeVirt management)
veyron:
  url: "https://veyron-api.veyron-system.svc.cluster.local:5151"
```

```bash
helm install ragnarok oci://ghcr.io/hypersdk/charts/ragnarok \
  --version 0.4.0 \
  --namespace ragnarok-system \
  --create-namespace \
  -f values-override.yaml
```

---

## Client Presentations

Technical and business decks are in [`docs/presentations/`](docs/presentations/):

| Deck | Description |
|------|-------------|
| `01-ragnarok-overview.pdf` | Executive overview — value prop and ROI |
| `02-ragnarok-architecture.pdf` | Technical architecture deep-dive |
| `03-ragnarok-deployment.pdf` | Deployment guide and cluster setup |
| `ragnarok-client.pdf` | Full client deck |

---

## Suite Context

Ragnarok pairs with the full HyperSDK platform suite:

- **[Veyron](https://github.com/hypersdk/veyron)** — KubeVirt VM management & dashboard
- **[Aether](https://github.com/hypersdk/aether)** — Universal runtime control plane
- **[PacketWolf](https://github.com/hypersdk/packetwolf)** — Network intelligence & security

---

<div align="center">

**Built by [Zyvor Labs](https://zyvor.dev)**

[Website](https://zyvor.dev) · [Docs](https://zyvor.dev/docs/ragnarok) · [Contact](mailto:sales@zyvor.dev) · [LinkedIn](https://linkedin.com/company/zyvor)

*Ragnarok is proprietary software. Source code is not public. Binaries are distributed via OCI Helm charts.*

</div>
