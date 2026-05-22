# Production deployment checklist

- [ ] Build and push images: `./scripts/publish-ghcr.sh` or tag release `v*`
- [ ] Set secrets: `k8s/examples/ragnarok-secrets.yaml` (JWT, admin hash, DB URL)
- [ ] Replace Postgres password in `k8s/overlays/prod/postgresql.yaml`
- [ ] Configure Ingress host/TLS in `k8s/base/ingress.yaml`
- [ ] Set `CORS_ORIGINS` to your UI origin (not `*`)
- [ ] Install Velero + BackupStorageLocation for DR
- [ ] Optional: `GRAFANA_URL`, `OPENAI_API_KEY`, LDAP/OIDC env vars
- [ ] Run `kubectl apply -k k8s/overlays/prod`

Helm alternative:

```bash
helm upgrade --install ragnarok ./charts/ragnarok \
  --set global.imageRegistry=ghcr.io/ssahani \
  --set backend.image.tag=0.2.0 \
  --set frontend.image.tag=0.2.0 \
  --set postgresql.enabled=true \
  --set postgresql.auth.password="$(openssl rand -base64 16)" \
  --set security.jwtSecret="$(openssl rand -base64 32)"
```
