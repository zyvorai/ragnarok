# Confidential fabric — cluster prerequisites

Install order for Ragnarok + Aether composite confidential workloads:

## 1. Confidential Containers (Kata) — Helm

```bash
./scripts/install-confidential-kata.sh
```

This installs:

- [Confidential Containers](https://github.com/confidential-containers/charts) (`coco` release in `coco-system`)
- [Zyvor RuntimeClasses](../../charts/zyvor-confidential-kata/) (`kata-clh-snp`, `kata-clh-tdx`, optional GPU)

**Requirements:** Helm 3.8+, kubectl, TEE-capable nodes (SEV-SNP / TDX).

On **k3s** / **RKE2**, distribution is auto-detected. Override with `K8S_DISTRIBUTION=k3s`.

## 2. SPIRE (Helm)

```bash
./scripts/install-confidential-spire.sh
./scripts/enable-confidential-production.sh --spire --mount-agent-socket
```

Or install everything:

```bash
./scripts/install-confidential-fabric.sh --enable-backend
```

**One-shot (recommended):** cluster fabric + pools + webhook + verify:

```bash
./scripts/install-confidential-platform-complete.sh --gpu
# with remote deploy:
./scripts/install-confidential-platform-complete.sh --deploy 212.8.252.194 sus
```

See [spire/README.md](./spire/README.md).

## 4. Runtime pools

```bash
./scripts/install-confidential-runtime-pools.sh
```

## 5. Scheduler admission webhook (optional)

Fail-closed placement validation for namespaces labeled `ragnarok.zyvor.dev/confidential-enforcement=true`:

```bash
./scripts/install-confidential-scheduler-webhook.sh
# or: ./scripts/install-confidential-fabric.sh --webhook
```

Hub UI: **Confidential computing** → **Enforcement mode** (copy `kubectl label namespace …`).

See [docs/guides/confidential/SCHEDULER-WEBHOOK.md](../../docs/guides/confidential/SCHEDULER-WEBHOOK.md).

## 6. Vault / ESO (optional)

Attest-gated secrets via External Secrets Operator:

```bash
./scripts/install-confidential-vault-eso.sh
```

See [docs/guides/confidential/VAULT-ESO-SECRET-RELEASE.md](../../docs/guides/confidential/VAULT-ESO-SECRET-RELEASE.md).

## 6. Composite Ragnarok + Aether

```bash
# Deploy Aether, then link hub:
../aether/scripts/deploy-remote.sh <host> <user>
./scripts/link-aether-composite.sh   # or full driver:
./scripts/deploy-composite-fabric-remote.sh <host> <user>
```

## Customer bundles

Linux amd64 tarballs include `scripts/install-confidential-kata.sh`, `charts/zyvor-confidential-kata/`, and this directory.
