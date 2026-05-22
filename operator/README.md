# Ragnarok Kubernetes Operator (scaffold)

Minimal operator deployment that runs the Ragnarok backend with cluster-admin RBAC. A future `RagnarokInstance` CRD and reconcile controller will manage Deployment, Ingress, DB URL, and cluster bindings.

CI validates manifests with `kubectl apply --dry-run=client` (see `.github/workflows/ci.yml`).

## Install

```bash
kubectl apply -f operator/config/crd.yaml
kubectl apply -f operator/config/rbac.yaml
kubectl apply -f operator/config/deployment.yaml
```

Set `RAGNAROK_IMAGE` in `deployment.yaml` to your GHCR tag, e.g. `ghcr.io/ssahani/ragnarok-backend:0.2.0`.

## Roadmap

- `RagnarokInstance` CRD for desired UI URL, DB backend, and cluster bindings
- Controller loop to reconcile Deployment + Ingress + Secrets
