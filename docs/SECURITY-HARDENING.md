# Security hardening guide

Production security checklist for Ragnarok and the confidential fabric.

## Authentication & access

- [ ] Change default admin password immediately after install
- [ ] Set strong `JWT_SECRET` (32+ random bytes); rotate via secret + rolling restart
- [ ] Enable OIDC or LDAP for enterprise SSO ([OIDC.md](OIDC.md); LDAP via Settings / env)
- [ ] Restrict `CORS_ORIGINS` to the UI origin only (never `*` in production)
- [ ] Use namespace ACLs and custom roles for tenant isolation
- [ ] Disable or firewall NodePort in favor of Ingress + TLS

## Network

- [ ] Apply base network policies: `k8s/base/network-policies.yaml`
- [ ] Apply operator allow policy: `deploy/confidential/allow-operator-network-policy.yaml`
- [ ] Run Cilium checklist: `docs/CILIUM_NETPOL_CHECKLIST.md`
- [ ] Scheduler webhook: use TLS listener + CA bundle (`docs/guides/confidential/SCHEDULER-WEBHOOK.md`)

## Confidential trust

- [ ] Dry-run trust policy: `POST /confidential/trust-policy/validate`
- [ ] Enable `RAGNAROK_TRUST_POLICY` only after validation passes
- [ ] Configure trust domains before multi-tenant production
- [ ] Enable confidential audit; schedule NDJSON export to immutable storage
- [ ] Sovereign deployments: set region lock + offline attestation as required
- [ ] SPIRE federation: verify `GET /confidential/spire/status` before cross-cluster identity

## Secrets

- [ ] Store DB URL and JWT in Kubernetes Secrets (not plain env in manifests)
- [ ] Store the signed **`trial.token` / `license.key`** in a Kubernetes Secret (`license.existingSecret`); never commit JWTs or `secrets/trial-ed25519-private.pem` to Git
- [ ] Rsync / deploy scripts exclude `secrets/` — mint tokens only on trusted build hosts ([LICENSING.md](LICENSING.md))
- [ ] Use Vault/ESO for attest-gated secret release (`docs/guides/confidential/VAULT-ESO-SECRET-RELEASE.md`)
- [ ] Never commit `.env`, kubeconfigs, or PATs to Git

## Operator & CRDs

- [ ] Run operator with leader election (`LEADER_ELECT=true`)
- [ ] Monitor `RagnarokInstance` conditions: BackendReady, FrontendReady, Reconciled
- [ ] Monitor `RuntimePool` conditions: NodesSynced, PoolReady

## API performance & availability

- [ ] Set resource requests/limits on backend and Postgres
- [ ] Use HA overlay: `k8s/overlays/prod` (replicas + PDBs)
- [ ] Tune caches for large clusters:
  - `RAGNAROK_POOL_CACHE_TTL_SECS` (default 15)
  - `RAGNAROK_FABRIC_PROBE_CACHE_TTL_SECS` (default 15)
  - `RAGNAROK_TEE_INVENTORY_CACHE_TTL_SECS` (default 15)

## Monitoring & incident response

- [ ] Configure Grafana/Prometheus (`deploy/monitoring/README.md`)
- [ ] Enable Velero backups and test restore
- [ ] Review Intelligence self-tuning signals (`/intelligence/self-tuning/status`)
- [ ] Use quarantine API for failed attestation: `POST /confidential/trust/enforce`

## Supply chain

- [ ] Pin images to digest or semver tags (GHCR: `./scripts/publish-ghcr.sh`)
- [ ] Register measured images before confidential VM create
- [ ] Scan container images in CI before deploy

## Related

- [docs/PRODUCTION.md](./PRODUCTION.md) — core deployment checklist
- [docs/guides/confidential/PRODUCTION.md](./guides/confidential/PRODUCTION.md) — confidential platform checklist
- [docs/guides/MIGRATION-CONFIDENTIAL-FABRIC.md](./guides/MIGRATION-CONFIDENTIAL-FABRIC.md) — upgrade paths
