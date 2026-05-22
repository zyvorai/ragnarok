# kubectl Deployment

For clusters without Helm, use manifests under `k8s/base/` and overlays under `k8s/overlays/`.

## Base install

```bash
kubectl apply -f k8s/base/namespace.yaml
kubectl apply -f k8s/base/rbac.yaml
kubectl apply -f k8s/base/
```

## Production overlay

```bash
kubectl apply -k k8s/overlays/prod
```

Patch `backend.database.url` and secrets via `k8s/overlays/prod/database-env-patch.yaml` or External Secrets (see `k8s/examples/external-secret.yaml`).

## Verify

```bash
kubectl get pods -n ragnarok
kubectl port-forward -n ragnarok svc/ragnarok-backend 5010:5010
curl http://localhost:5010/health
```

See [DEPLOYMENT.md](DEPLOYMENT.md) for troubleshooting.
