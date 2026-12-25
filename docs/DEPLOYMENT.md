# Ragnarok - Deployment Guide

This guide covers production deployment scenarios for Ragnarok.

## Table of Contents

- [Prerequisites](#prerequisites)
- [Deployment Methods](#deployment-methods)
- [Production Configuration](#production-configuration)
- [Security Hardening](#security-hardening)
- [High Availability](#high-availability)
- [Monitoring](#monitoring)
- [Troubleshooting](#troubleshooting)

## Prerequisites

### Required

- **Kubernetes cluster** 1.28 or higher
- **KubeVirt** installed and running
- **kubectl** configured with cluster access
- **Helm** 3.x (for Helm deployment)
- **cert-manager** (recommended for TLS)
- **Ingress controller** (nginx or traefik)

### Recommended

- **Cilium** for advanced networking
- **Prometheus** for metrics
- **Grafana** for dashboards
- **MinIO** or S3 for backups

## Deployment Methods

### Method 1: Helm Chart (Recommended)

```bash
# Add Helm repository (when published)
helm repo add ragnarok https://charts.ragnarok.io
helm repo update

# Install with default values
helm install ragnarok ragnarok/ragnarok \
  --namespace ragnarok \
  --create-namespace

# Or install from local chart
helm install ragnarok ./charts/ragnarok \
  --namespace ragnarok \
  --create-namespace \
  --values ./charts/ragnarok/values-production.yaml
```

### Method 2: Kubernetes Manifests

```bash
# Create namespace
kubectl create namespace ragnarok

# Apply RBAC (ClusterRole for cross-namespace VM access where required)
kubectl apply -f k8s/base/rbac.yaml

# Create secrets (no defaults shipped — all values are required)
kubectl create secret generic ragnarok-secrets \
  --from-literal=database-url="sqlite:/app/data/ragnarok.db?mode=rwc" \
  --from-literal=jwt-secret="$(openssl rand -base64 32)" \
  --from-literal=admin-password-hash="$(htpasswd -nbBC 12 '' 'YOUR_PASSWORD' | cut -d: -f2)" \
  -n ragnarok

# Apply NetworkPolicies (default-deny + explicit allow rules)
kubectl apply -f k8s/base/network-policies.yaml

# Deploy backend
kubectl apply -f k8s/base/backend-deployment.yaml
kubectl apply -f k8s/base/backend-service.yaml

# Deploy frontend (runs on port 5010 as non-root)
kubectl apply -f k8s/base/frontend-deployment.yaml
kubectl apply -f k8s/base/frontend-service.yaml

# Deploy ingress
kubectl apply -f k8s/base/ingress.yaml
```

### Method 3: Remote server (SSH)

`deploy-remote.sh` is a thin wrapper around **`scripts/deploy-all-remote.sh`**, modeled after the VMRogue remote driver: phased logs, defaults (`DEPLOY_HOST` / `DEPLOY_USER`, typically **<ephemeral-ip>** and **operator**), `sudo` when the SSH user is not root, and **rsync → build → import images → kubectl apply → delete checkout** on the remote.

**Prerequisites on the remote:** working **kubectl** against a cluster (e.g. k3s), **KubeVirt** already installed, and **podman** or **docker** for image builds. The script does **not** install KubeVirt or k3s.

```bash
# From repo root — first time on a clean host (needs sudo for OS packages if not root):
./scripts/deploy-remote.sh <host> <user> --with-deps
./scripts/deploy-remote.sh <host> <user> [password]

# Defaults (if env not set): host <ephemeral-ip>, user operator
./scripts/deploy-remote.sh

# Example: NLDW3 k3s node (SSH key; no password arg)
./scripts/deploy-remote.sh <ephemeral-ip> operator
# UI http://<ephemeral-ip>:30061  API http://<ephemeral-ip>:30062
# Login: admin / <randomly generated password, printed once at the end of the
# deploy and saved to ~/.ragnarok/deploy-<ephemeral-ip>.env — save it now>

# Confidential fabric: Kata via Helm + Axiom composite hub (see docs/CONFIDENTIAL.md)
./scripts/install-confidential-kata.sh
./scripts/deploy-composite-fabric-remote.sh <ephemeral-ip> operator

# Fast redeploy from GHCR (no remote compile): see docs/PRODUCTION_GHCR_POSTGRES.md
USE_GHCR_IMAGES=1 GHCR_TAG=0.2.0 ./scripts/deploy-remote.sh <ephemeral-ip> operator

# VMRogue-style quick: skip compile + image build/import; re-apply manifests + rollout
./scripts/deploy-remote.sh <host> <user> --quick

# Legacy “skip OS bootstrap only”, still compile and build images:
./scripts/deploy-remote.sh <host> <user> --fast

# Dependencies only (rsync + install-deps path), then exit:
./scripts/deploy-remote.sh <host> <user> --deps-only

# Uninstall
./scripts/deploy-remote.sh <host> <user> --uninstall

# Enterprise SSO (Keycloak) — provision IdP, then deploy with OIDC + in-cluster IdP proxy
./scripts/provision-keycloak-ragnarok-oidc.sh
set -a && source contrib/zyvorai-oidc-keycloak.env.example && set +a
RAGNAROK_ADMIN_PASSWORD='<choose-a-password>' \
OIDC_CLIENT_SECRET='<from provision>' \
  ./scripts/deploy-remote.sh <host> <user> --with-oidc
# See docs/OIDC.md for architecture (browser → public IdP; backend → ragnarok-oidc-idp-proxy)
```

Optional **password** is the third positional argument (requires `sshpass` locally). Override checkout directory with env **`DEPLOY_DIR`** (path relative to remote `$HOME`, default `.deployment/ragnarok`).

**OIDC / SSO:** pass `--with-oidc` (or `RAGNAROK_DEPLOY_WITH_OIDC=1`) with `OIDC_ISSUER` / `OIDC_CLIENT_ID` / `OIDC_CLIENT_SECRET` (and usually `OIDC_REDIRECT_URI`). The driver writes `k8s/base/oidc-env.generated.env` and applies the hostNetwork IdP proxy + backend env via `scripts/lib/apply-oidc-remote.sh`. Full guide: [OIDC.md](OIDC.md).

### Feature verify pipeline

After deploy, run the full **test → deploy → verify** flow or API smoke only. See [REMOTE_FEATURE_VERIFY.md](./REMOTE_FEATURE_VERIFY.md).

```bash
# Local tests + quick redeploy + remote API smoke (RBAC, MFA, sessions, etc.)
DEPLOY_HOST=<ephemeral-ip> ./scripts/test-all-deploy-remote.sh --quick

# Verify live API without redeploying
./scripts/verify-features-remote.sh <ephemeral-ip> operator

make test-deploy-remote
make verify-features-remote DEPLOY_HOST=<ephemeral-ip>
```

## Production Configuration

### Evaluation / license token

Ragnarok is proprietary. Every deployment needs a signed **`trial.token`** (Ed25519 JWT) — typically shipped in the customer tarball or injected at deploy time. There is **no** keyless first-boot clock; expiry is in the JWT.

| Path | How |
|------|-----|
| Binary package | Keep `trial.token` beside `./ragnarok` |
| Kubernetes / Helm | `--set license.key=<jwt>` or `license.existingSecret` (key `license.key`) |
| Env | `RAGNAROK_TRIAL_TOKEN` or legacy `RAGNAROK_LICENSE_KEY` |
| Remote deploy | Set `RAGNAROK_TRIAL_TOKEN` on the backend Deployment / Secret after `./scripts/deploy-remote.sh` |

Verify:

```bash
curl -s http://<api-host>/api/v1/license/status
# {"licensed":true,"design":"signed-trial-token",...}
```

Sales mint tokens only from the private repo: `python3 scripts/trial-tool.py issue …`. See [LICENSING.md](LICENSING.md) and [AFTER-TRIAL.md](AFTER-TRIAL.md).

### 1. Database Setup

Ragnarok uses SQLite by default. The database file is created automatically.

```yaml
# values-production.yaml
backend:
  env:
    DATABASE_URL: "sqlite:/app/data/ragnarok.db?mode=rwc"
```

### 2. TLS Configuration

**Architecture:** TLS is disabled by default (`TLS_ENABLED=false`). When deploying behind an Ingress controller or reverse proxy, TLS should be terminated at the edge — do not enable backend TLS. For standalone deployments without an Ingress, set `TLS_ENABLED=true` to enable built-in Rustls with auto-generated self-signed certificates, or provide your own via `TLS_CERT_PATH` / `TLS_KEY_PATH`.

#### Using cert-manager

```yaml
ingress:
  enabled: true
  className: nginx
  annotations:
    cert-manager.io/cluster-issuer: "letsencrypt-prod"
  tls:
    - secretName: ragnarok-tls
      hosts:
        - ragnarok.your-domain.com
```

#### Manual Certificates

```bash
kubectl create secret tls ragnarok-tls \
  --cert=path/to/cert.pem \
  --key=path/to/key.pem \
  -n ragnarok
```

### 3. Ingress Configuration

#### Nginx Ingress

```yaml
ingress:
  className: nginx
  annotations:
    nginx.ingress.kubernetes.io/proxy-body-size: "0"
    nginx.ingress.kubernetes.io/websocket-services: "ragnarok-backend"
    nginx.ingress.kubernetes.io/ssl-redirect: "true"
    nginx.ingress.kubernetes.io/force-ssl-redirect: "true"
```

#### Traefik Ingress

```yaml
ingress:
  className: traefik
  annotations:
    traefik.ingress.kubernetes.io/router.entrypoints: websecure
    traefik.ingress.kubernetes.io/router.tls: "true"
```

## Security Hardening

### 0. Rate Limiting & Access Control

The backend includes built-in security features:

- **Global rate limiting**: 120 requests/min per IP (configure via `RAGNAROK_RATE_LIMIT_PER_MINUTE`)
- **Admin-only destructive operations**: `DELETE /vms/{id}` and `DELETE /plugins/{id}` require Admin role
- **Audit logging**: All mutations are logged with user, action, resource, and status code. Query via `GET /api/v1/audit`
- **Request tracing**: Every request gets an `X-Request-Id` header for correlation

### 1. RBAC Permissions

RBAC is **namespace-scoped by default** (Role + RoleBinding, not ClusterRole). The backend also enforces namespace scoping at the API level — all operations are restricted to the configured `DEFAULT_NAMESPACE`.

Review and customize permissions in `k8s/base/rbac.yaml`:

```yaml
# Already scoped to ragnarok namespace
apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata:
  name: ragnarok
  namespace: ragnarok
rules:
- apiGroups: ["kubevirt.io"]
  resources: ["virtualmachines"]
  verbs: ["get", "list", "watch", "create", "update", "delete"]
```

### 2. Network Policies

Network policies are **included by default** in `k8s/base/network-policies.yaml`:

- **Default deny all** ingress and egress in the namespace
- **Frontend**: allows ingress from ingress controller only
- **Backend**: allows ingress from frontend/ingress, egress to K8s API, Prometheus, PostgreSQL
- **PostgreSQL**: allows ingress from backend only

```bash
kubectl apply -f k8s/base/network-policies.yaml
```

### 3. Pod Security

```yaml
securityContext:
  runAsNonRoot: true
  runAsUser: 1000
  fsGroup: 1000
  seccompProfile:
    type: RuntimeDefault

containerSecurityContext:
  allowPrivilegeEscalation: false
  capabilities:
    drop:
    - ALL
  readOnlyRootFilesystem: true
```

### 4. Secrets Management

#### Using Sealed Secrets

```bash
# Install sealed-secrets controller
kubectl apply -f https://github.com/bitnami-labs/sealed-secrets/releases/download/v0.18.0/controller.yaml

# Create sealed secret
kubeseal --format=yaml < secret.yaml > sealed-secret.yaml
kubectl apply -f sealed-secret.yaml
```

#### Using External Secrets Operator

```yaml
apiVersion: external-secrets.io/v1beta1
kind: ExternalSecret
metadata:
  name: ragnarok-secrets
spec:
  secretStoreRef:
    name: vault-backend
    kind: SecretStore
  target:
    name: ragnarok-secrets
  data:
  - secretKey: database-url
    remoteRef:
      key: ragnarok/database-url
  - secretKey: jwt-secret
    remoteRef:
      key: ragnarok/jwt-secret
```

## High Availability

### 1. Multiple Replicas

```yaml
backend:
  replicaCount: 3
  autoscaling:
    enabled: true
    minReplicas: 3
    maxReplicas: 10
    targetCPUUtilizationPercentage: 80

frontend:
  replicaCount: 3
  autoscaling:
    enabled: true
    minReplicas: 3
    maxReplicas: 10
```

### 2. Pod Disruption Budgets

```yaml
apiVersion: policy/v1
kind: PodDisruptionBudget
metadata:
  name: ragnarok-backend-pdb
spec:
  minAvailable: 2
  selector:
    matchLabels:
      app: ragnarok-backend
```

### 3. Anti-Affinity Rules

```yaml
affinity:
  podAntiAffinity:
    preferredDuringSchedulingIgnoredDuringExecution:
    - weight: 100
      podAffinityTerm:
        labelSelector:
          matchExpressions:
          - key: app.kubernetes.io/name
            operator: In
            values:
            - ragnarok
        topologyKey: kubernetes.io/hostname
```

### 4. Database High Availability

```yaml
postgresql:
  replication:
    enabled: true
    readReplicas: 2
  persistence:
    enabled: true
    size: 50Gi
    storageClass: fast-ssd
```

## Monitoring

### App-Level Metrics

The backend exports application metrics at `GET /metrics` (unauthenticated) in Prometheus text format:

- `ragnarok_http_requests_total{method, path, status}` - Total request count
- `ragnarok_http_request_duration_seconds{method, path}` - Request latency histogram (buckets: 5ms to 10s)
- `ragnarok_http_errors_total{method, path, status}` - Error response count (4xx/5xx)

Path labels use `:id` placeholders to prevent high-cardinality (e.g., `/api/v1/vms/:id/start`).

### 1. Prometheus ServiceMonitor

```yaml
apiVersion: monitoring.coreos.com/v1
kind: ServiceMonitor
metadata:
  name: ragnarok
spec:
  selector:
    matchLabels:
      app: ragnarok
  endpoints:
  - port: http
    path: /metrics
    interval: 30s
```

### 2. Grafana Dashboards

Import the provided Grafana dashboards from `docs/grafana/`:

```bash
kubectl create configmap ragnarok-dashboard \
  --from-file=docs/grafana/dashboard.json \
  -n monitoring
```

### 3. Alerts

```yaml
apiVersion: monitoring.coreos.com/v1
kind: PrometheusRule
metadata:
  name: ragnarok-alerts
spec:
  groups:
  - name: ragnarok
    interval: 30s
    rules:
    - alert: RagnarokDown
      expr: up{job="ragnarok"} == 0
      for: 5m
      annotations:
        summary: "Ragnarok is down"
```

## Backup and Disaster Recovery

### 1. Database Backups

```bash
# Using pg_dump
kubectl exec -it postgresql-0 -- pg_dump -U postgres ragnarok > backup.sql

# Using Velero
velero backup create ragnarok-backup --include-namespaces ragnarok
```

### 2. VM Snapshots

Configure automatic VM snapshots in the application settings.

## Performance Tuning

### 1. Backend Optimization

```yaml
backend:
  resources:
    requests:
      cpu: 500m
      memory: 512Mi
    limits:
      cpu: 2000m
      memory: 2Gi

  env:
    RUST_LOG: "info"  # Reduce logging in production
    SQLX_MAX_CONNECTIONS: "50"
```

### 2. Database Connection Pooling

```yaml
backend:
  env:
    DATABASE_MAX_CONNECTIONS: "100"
    DATABASE_MIN_CONNECTIONS: "10"
    DATABASE_IDLE_TIMEOUT: "600"
```

### 3. Caching

Enable Redis for caching:

```yaml
redis:
  enabled: true
  master:
    persistence:
      enabled: false

backend:
  env:
    REDIS_URL: "redis://ragnarok-redis-master:6379"
    CACHE_TTL: "300"
```

## Troubleshooting

### Common Issues

#### 1. Backend Can't Connect to Kubernetes

```bash
# Check RBAC permissions
kubectl auth can-i get virtualmachines --as=system:serviceaccount:ragnarok:ragnarok

# Check service account
kubectl get serviceaccount ragnarok -n ragnarok
```

#### 2. Database Connection Failures

```bash
# Test database connectivity
kubectl run -it --rm debug --image=postgres:16 --restart=Never -- \
  psql postgres://user:pass@host:5432/ragnarok

# Check database logs
kubectl logs -n ragnarok postgresql-0
```

#### 3. WebSocket Connection Issues

Check ingress annotations for WebSocket support:

```yaml
nginx.ingress.kubernetes.io/websocket-services: "ragnarok-backend"
```

#### 4. `402 LICENSE_EXPIRED` / unlicensed API

Authenticated routes require a valid signed trial/commercial JWT. Check status first:

```bash
curl -s http://<api>/api/v1/license/status | jq
kubectl -n ragnarok get secret ragnarok-trial-token -o jsonpath='{.data.token}' 2>/dev/null | base64 -d | head -c 40; echo
kubectl -n ragnarok set env deployment/ragnarok-backend --list | grep RAGNAROK_TRIAL
```

Install or renew `trial.token` / `RAGNAROK_TRIAL_TOKEN` / Helm `license.key`. HMAC-era keys and wrong product tags are rejected. See [LICENSING.md](LICENSING.md).

### Debugging Commands

```bash
# Check all resources
kubectl get all -n ragnarok

# View logs
kubectl logs -n ragnarok -l app=ragnarok-backend --tail=100 -f

# Describe pod
kubectl describe pod -n ragnarok ragnarok-backend-xxx

# Execute into pod
kubectl exec -it -n ragnarok ragnarok-backend-xxx -- /bin/sh

# Check events
kubectl get events -n ragnarok --sort-by='.lastTimestamp'
```

## Upgrade Guide

### Helm Upgrade

```bash
helm upgrade ragnarok ./charts/ragnarok \
  --namespace ragnarok \
  --values values-production.yaml
```

### Rolling Update

```bash
kubectl set image deployment/ragnarok-backend \
  backend=ragnarok-backend:v0.2.0 \
  -n ragnarok
```

### Database Migration

```bash
# Run migrations
kubectl exec -it ragnarok-backend-xxx -- \
  /app/ragnarok-backend migrate
```

## Next Steps

- [Configure monitoring](docs/MONITORING.md)
- [Set up backups](docs/BACKUP.md)
- [Performance tuning](docs/PERFORMANCE.md)
- [Security audit](docs/SECURITY.md)
