# Ragnarok Kubernetes Operator

Reconciles `RagnarokInstance` and `RuntimePool` CRDs: Deployments, Services, Ingress, secrets, pool node labels, and status conditions.

CI validates manifests with `kubectl apply --dry-run=client` (see `.github/workflows/ci.yml`).

## Install

```bash
./scripts/install-confidential-operator.sh
# or build locally:
./scripts/install-confidential-operator.sh --build
```

Manual apply:

```bash
kubectl apply -f operator/config/crd.yaml
kubectl apply -f operator/config/runtime-pool-crd.yaml
kubectl apply -f operator/config/rbac.yaml
kubectl apply -f deploy/confidential/allow-operator-network-policy.yaml  # if using network policies
kubectl apply -f operator/config/controller-deployment.yaml
kubectl apply -f deploy/confidential/runtime-pools/
```

Set `OPERATOR_IMAGE` / `RAGNAROK_IMAGE` env on the controller Deployment for your GHCR tags.

## RagnarokInstance

Watches namespaced `RagnarokInstance` CRs and ensures:

| Resource | Name pattern |
|----------|----------------|
| Deployment (backend) | `ragnarok-<instance>` |
| Deployment (frontend) | `ragnarok-<instance>-ui` |
| Service (API) | `ragnarok-<instance>-api` |
| Ingress | when `spec.ingressHost` is set |
| Secrets | DB URL + JWT when set in spec |

**Status conditions:**

- `Reconciled` — reconcile loop completed
- `BackendReady` — backend Deployment has ready replicas
- `FrontendReady` — UI Deployment has ready replicas

**Phase:** `Ready`, `Degraded`, or `Error`

## RuntimePool

Cluster-scoped `RuntimePool` reconciliation:

- Counts matching nodes; sets `status.nodeCount`, `status.readyNodes`, `status.phase`
- Labels ready nodes: `ragnarok.zyvor.dev/runtime-pool-member`, `runtime-pool-ready`
- Removes stale labels from nodes that no longer match
- **Conditions:** `NodesSynced`, `PoolReady`

## Leader election

Enabled by default (`LEADER_ELECT=true`). Lease: `ragnarok-operator-leader` in `POD_NAMESPACE`.

## Ansible

```bash
ansible-playbook ansible/playbooks/confidential-fabric.yml -e ragnarok_repo_root="$(pwd)"
```

Modules: `zyvor.ragnarok.ragnarok_instance`, `zyvor.ragnarok.ragnarok_runtime_pool`.

## Docs

- [docs/guides/confidential/PRODUCTION.md](../docs/guides/confidential/PRODUCTION.md)
- [docs/guides/MIGRATION-CONFIDENTIAL-FABRIC.md](../docs/guides/MIGRATION-CONFIDENTIAL-FABRIC.md)
