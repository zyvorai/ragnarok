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

## OIDC / SSO hangs or fails

Browser authorize must hit the **public** IdP. Backend token/userinfo should use explicit endpoints (often `ragnarok-oidc-idp-proxy` when pods cannot egress to the IdP). Full matrix: [OIDC.md](OIDC.md).

```bash
curl -sS http://<api>:30062/api/v1/auth/config | jq .oidc_enabled
kubectl -n ragnarok-oidc get pods -l app=ragnarok-oidc-idp-proxy
kubectl -n ragnarok set env deployment/ragnarok-backend --list | grep -E 'OIDC_(TOKEN|USERINFO|ISSUER)'
```

## Velero / DR empty

Install [Velero](https://velero.io/) in the cluster; Ragnarok lists CRs but does not install Velero.

## License / trial (`402 LICENSE_EXPIRED`)

Evaluation needs a valid signed `trial.token` (Ed25519 JWT). There is no keyless DB clock.

```bash
curl -s http://<api>/api/v1/license/status | jq
# expect: "design": "signed-trial-token", "licensed": true while valid
```

| Symptom | Fix |
|---------|-----|
| `licensed: false`, no token | Install `trial.token` beside the binary or set `RAGNAROK_TRIAL_TOKEN` / Helm `license.key` |
| Token set but still unlicensed | Wrong product tag, typo, or HMAC-era key — re-issue with `scripts/trial-tool.py` |
| Expired | Email **sales@zyvor.dev** for a renewed JWT |

After changing the token, restart the backend pod or process. See [LICENSING.md](LICENSING.md).

## CI / tests locally

```bash
cd backend && cargo test
```

If tests fail after DB changes, ensure tests use `ragnarok::db::connect_and_migrate`.

See [DEPLOYMENT.md](DEPLOYMENT.md) for more production issues.
