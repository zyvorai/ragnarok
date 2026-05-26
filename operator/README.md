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

## Controller (v0.4.0)

A minimal reconciler watches `RagnarokInstance` CRs and ensures a `ragnarok-<instance>` Deployment exists.

Also reconciles cluster-scoped `RuntimePool` CRs (`operator/config/runtime-pool-crd.yaml`) — updates `status.nodeCount` / `status.readyNodes` from matching nodes.

```bash
cd operator/controller && go build -o ragnarok-operator .
kubectl apply -f operator/config/runtime-pool-crd.yaml
kubectl apply -f deploy/confidential/runtime-pools/
kubectl apply -f operator/config/crd.yaml
kubectl apply -f operator/config/rbac.yaml
kubectl apply -f operator/config/controller-deployment.yaml
```

Build image locally or set `RAGNAROK_IMAGE` for the backend container tag.

## Reconciled resources (v0.4+)

- `Deployment` `ragnarok-<instance>` from `spec.image`
- `Service` `ragnarok-<instance>-api` (ClusterIP :5010)
- `Ingress` when `spec.ingressHost` is set (routes `/` to the Service)
- `Secret` `ragnarok-<instance>-db` when `spec.databaseUrl` is set → `DATABASE_URL` env on the backend container

## Roadmap

- Leader election and status conditions
