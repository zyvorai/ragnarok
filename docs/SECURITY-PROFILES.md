# Security profiles and runtime pools

Tenants choose a **security profile** instead of raw `runtimeClassName` values.

| Profile | Default pool | Confidential | Use case |
|---------|--------------|--------------|----------|
| `sovereign-high` | `pool-sovereign-high-snp` | Strict SEV-SNP | Regulated / sovereign workloads |
| `standard-confidential` | `pool-standard-confidential-snp` | SEV-SNP | Default enterprise VMs |
| `sandbox` | `pool-sandbox-kata` | Off | Development |

## VM create (Ragnarok API)

```json
{
  "name": "api-svc",
  "security_profile": "sovereign-high",
  "cpu": 4,
  "memory": "8Gi",
  "disk": "40Gi",
  "image": "quay.io/containerdisks/ubuntu:22.04"
}
```

The API resolves `runtime_pool_ref`, applies `confidential` defaults, and sets labels:

- `ragnarok.zyvor.dev/security-profile`
- `ragnarok.zyvor.dev/runtime-pool`
- `ragnarok.zyvor.dev/runtime-class`

## Aether workloads

In Aether YAML, set the same profile under `confidential`:

```yaml
confidential:
  enabled: true
  securityProfile: sovereign-high
```

Aether maps `securityProfile` → `kataRuntimeClass` via the linked Ragnarok pool catalog when `RAGNAROK_URL` is configured.

## RuntimePool CRD

```bash
./scripts/install-confidential-runtime-pools.sh
kubectl get runtimepools.ragnarok.io
```

## Scheduler admission

`POST /api/v1/confidential/scheduler/admit` evaluates placement requirements (`confidential`, `secureBoot`) for a node. Optional cluster webhook: [scheduler-admission-webhook.yaml](../deploy/confidential/scheduler-admission-webhook.yaml).
