# Production deployment checklist

Core Ragnarok production readiness. For confidential fabric, also see [guides/confidential/PRODUCTION.md](./guides/confidential/PRODUCTION.md) and [SECURITY-HARDENING.md](./SECURITY-HARDENING.md).

## Images & cluster

- [ ] **Evaluation / commercial token** — signed `trial.token` or Helm `license.key` / `license.existingSecret` ([LICENSING.md](./LICENSING.md)); verify `GET /api/v1/license/status` shows `design: signed-trial-token`
- [ ] Build and push images: `./scripts/publish-ghcr.sh` or tag release `v*`
- [ ] Set secrets: `k8s/examples/ragnarok-secrets.yaml` (JWT, admin hash, DB URL)
- [ ] Create the `ragnarok-postgresql` Secret with a generated password (commands at the top of `k8s/overlays/prod/postgresql.yaml`)
- [ ] Configure Ingress host/TLS in `k8s/base/ingress.yaml`
- [ ] Set `CORS_ORIGINS` to your UI origin (not `*`)
- [ ] Install Velero + BackupStorageLocation for DR
- [ ] Optional: `GRAFANA_URL`, `OPENAI_API_KEY`, LDAP/OIDC (see [OIDC.md](OIDC.md); prefer `--with-oidc` remote deploy)
- [ ] Run `kubectl apply -k k8s/overlays/prod`

Helm alternative:

```bash
helm upgrade --install ragnarok ./charts/ragnarok \
  --set global.imageRegistry=ghcr.io/ssahani \
  --set backend.image.tag=0.4.0 \
  --set frontend.image.tag=0.4.0 \
  --set postgresql.enabled=true \
  --set postgresql.auth.password="$(openssl rand -base64 16)" \
  --set security.jwtSecret="$(openssl rand -base64 32)"
```

## Operator (optional)

- [ ] Apply `operator/config/crd.yaml` + `controller-deployment.yaml`
- [ ] Or use Ansible: `ansible/playbooks/confidential-fabric.yml`
- [ ] Confirm `RagnarokInstance` status conditions reach Ready

## Confidential platform (optional)

- [ ] `./scripts/install-confidential-platform-complete.sh` or Ansible playbook
- [ ] `./scripts/confidential-platform-verify.sh`
- [ ] Platform summary phase **Operational** on `/confidential` hub
- [ ] Trust policy validated before `RAGNAROK_TRUST_POLICY` enforcement

## Performance tuning

| Variable | Default | Purpose |
|----------|---------|---------|
| `RAGNAROK_POOL_CACHE_TTL_SECS` | 15 | Runtime pool list cache |
| `RAGNAROK_FABRIC_PROBE_CACHE_TTL_SECS` | 15 | CoCo / RuntimeClass probes |
| `RAGNAROK_TEE_INVENTORY_CACHE_TTL_SECS` | 15 | Node TEE label inventory |

Increase TTL on large clusters to reduce Kubernetes API load on the Confidential hub.

## Migration

- SQLite → PostgreSQL: [MIGRATION.md](./MIGRATION.md)
- Standard → confidential fabric: [guides/MIGRATION-CONFIDENTIAL-FABRIC.md](./guides/MIGRATION-CONFIDENTIAL-FABRIC.md)

## Automation

- **Ansible:** [ansible/README.md](../ansible/README.md)
- **Terraform:** `terraform/provider/ragnarok/`
- **Verify script:** `scripts/confidential-platform-verify.sh` (CI-friendly)
