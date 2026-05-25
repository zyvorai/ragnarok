# External Secrets setup (Track 2 P2)

Production overlay includes `k8s/overlays/prod/externalsecret-ragnarok.yaml`.

## Prerequisites

1. Install [External Secrets Operator](https://external-secrets.io/) in the cluster.
2. Create a `ClusterSecretStore` (example name: `vault-backend`) pointing at your vault.

## Apply

```bash
kubectl apply -k k8s/overlays/prod
```

The `ExternalSecret` syncs into Secret `ragnarok-secrets` with keys:

- `jwt-secret`
- `admin-password-hash`
- `database-url`

Wire these in `backend-deployment` / `database-env-patch.yaml` via `secretKeyRef` (already supported in the prod overlay env patch).

## Validation

```bash
kubectl get externalsecret -n ragnarok
kubectl get secret ragnarok-secrets -n ragnarok -o yaml
```
