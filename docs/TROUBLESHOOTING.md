# Troubleshooting

## Backend pod not ready

```bash
kubectl logs -n ragnarok deploy/ragnarok-backend
kubectl describe pod -n ragnarok -l app=ragnarok-backend
```

Common causes: missing `DATABASE_URL`, invalid JWT secret, cannot reach Kubernetes API.

## Database migration errors

- **SQLite**: ensure writable path in `DATABASE_URL`
- **PostgreSQL**: check connectivity; migrations live in `backend/migrations_postgres/`

## VMs stuck Pending

Use VM **Diagnosis** tab or State Intelligence API. Typical causes: insufficient node resources, PVC not bound, image pull errors.

## Console/VNC fails

- Verify KubeVirt subresources and network policies allow virt-api/virt-launcher access
- WebSocket auth uses `?token=` query param — ensure JWT not expired

## Multi-cluster errors

`Cluster '<id>' not found` or kubeconfig errors: verify `kubeconfig_path` is mounted in the backend pod and `X-Cluster-Id` matches registry.

## GitOps reconcile slow/fails

- Check repo URL, branch, token, and network from backend to Git
- Use `dry_run=true` first: `POST /gitops/repositories/{id}/reconcile?dry_run=true`
- Reconcile clones the repo **once per run** (not per manifest)

## Velero / DR empty

Install [Velero](https://velero.io/) in the cluster; Ragnarok lists CRs but does not install Velero.

## CI / tests locally

```bash
cd backend && cargo test
```

If tests fail after DB changes, ensure tests use `ragnarok::db::connect_and_migrate`.

See [DEPLOYMENT.md](DEPLOYMENT.md) for more production issues.
