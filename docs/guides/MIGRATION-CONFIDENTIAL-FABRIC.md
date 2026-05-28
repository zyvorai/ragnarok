# Migrating to the confidential fabric

Guide for clusters already running Ragnarok (standard KubeVirt) that need the confidential computing platform (RuntimePools, Kata, SPIRE, trust domains).

## Prerequisites

- KubeVirt installed and healthy
- Nodes labeled for TEE where applicable (`node.kubernetes.io/sev-snp=true`, etc.)
- Ragnarok backend ≥ 0.4.0 with confidential APIs enabled

## Path A — Greenfield confidential install

Use when the cluster has no confidential workloads yet:

```bash
./scripts/install-confidential-platform-complete.sh
# or
ansible-playbook ansible/playbooks/confidential-fabric.yml -e ragnarok_repo_root="$(pwd)"
```

Verify:

```bash
./scripts/confidential-platform-verify.sh
```

Hub: **Confidential computing** → confirm **Platform summary** phase is Operational.

## Path B — Existing Ragnarok → add confidential layer

1. **Back up** Postgres and Velero schedules (`docs/MIGRATION.md`).
2. **Enable backend env** (no downtime if rolling update):
   - `RAGNAROK_CONFIDENTIAL=1`
   - Optional: `AETHER_URL`, `RAGNAROK_TRUST_POLICY`
3. **Install cluster components** (order matters):
   ```bash
   ./scripts/install-confidential-kata.sh      # CoCo + RuntimeClasses
   ./scripts/install-confidential-spire.sh   # optional identity
   ./scripts/install-confidential-runtime-pools.sh
   ./scripts/install-confidential-operator.sh
   ```
4. **Apply network policies** for operator egress if using default deny:
   - `deploy/confidential/allow-operator-network-policy.yaml`
5. **Validate trust policy** before enforcement:
   ```bash
   curl -sf -H "Authorization: Bearer $TOKEN" \
     -H 'Content-Type: application/json' \
     -d '{"policy":{"require":["attestation_required"]}}' \
     "$API_BASE/api/v1/confidential/trust-policy/validate"
   ```
6. **Enable scheduler webhook** (optional, last):
   ```bash
   ./scripts/install-confidential-scheduler-webhook.sh
   ```

## Path C — Standard VMs → confidential VMs

Existing VMs are unchanged. For new confidential workloads:

1. Create VMs with a **security profile** (`sovereign-high`, `standard-confidential`, `sandbox`) or explicit `confidential:` block — see [SECURITY-PROFILES.md](../SECURITY-PROFILES.md).
2. Register **trust domains** mapping namespaces to allowed pools (`/governance/trust-domains`).
3. Use **Kata workloads API** for GPU/confidential pods: `POST /confidential/kata/workloads`.

Migration of a running VM to confidential mode typically requires **recreate** with measured image digest and attestation enabled — live conversion is not supported.

## Path D — SQLite lab → PostgreSQL production + confidential

1. Follow [MIGRATION.md](../MIGRATION.md) SQLite → PostgreSQL.
2. Run Path A or B confidential install on the production cluster.
3. Re-create trust domains and measured images (not auto-migrated from SQLite).

## Rollback

| Component | Rollback |
|-----------|----------|
| Trust policy | Unset `RAGNAROK_TRUST_POLICY` / `RAGNAROK_TRUST_ENFORCE` |
| Scheduler webhook | Delete `validatingwebhookconfiguration/ragnarok-confidential-placement` |
| Operator | Scale operator Deployment to 0; stale pool labels remain until resumed |
| RuntimePools | Delete CRs; built-in pool specs still served from API defaults |
| Kata/CoCo | Uninstall per Kata docs; existing Kata pods must drain first |

## Ansible / GitOps

- **Ansible:** `ansible/playbooks/confidential-fabric.yml`
- **Terraform:** `terraform/ragnarok/` for core Ragnarok; apply pool manifests via `deploy/confidential/runtime-pools/`
- **Verify in CI:** `scripts/confidential-platform-verify.sh` with `API_BASE` pointed at staging

## Checklist

- [ ] Platform summary `phase: Operational`
- [ ] At least one RuntimePool `Ready`
- [ ] Trust policy validated (Hub card or API)
- [ ] Audit export tested (`/governance/confidential-audit/export`)
- [ ] Production checklist: [PRODUCTION.md](./confidential/PRODUCTION.md)
