# KubeVM Studio - Deployment Guide

This guide covers production deployment scenarios for KubeVM Studio.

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
- **PostgreSQL** 12+ for database
- **MinIO** or S3 for backups

## Deployment Methods

### Method 1: Helm Chart (Recommended)

```bash
# Add Helm repository (when published)
helm repo add kubevm-studio https://charts.kubevm-studio.io
helm repo update

# Install with default values
helm install kubevm-studio kubevm-studio/kubevm-studio \
  --namespace kubevm-studio \
  --create-namespace

# Or install from local chart
helm install kubevm-studio ./charts/kubevm-studio \
  --namespace kubevm-studio \
  --create-namespace \
  --values ./charts/kubevm-studio/values-production.yaml
```

### Method 2: Kubernetes Manifests

```bash
# Create namespace
kubectl create namespace kubevm-studio

# Apply RBAC
kubectl apply -f k8s/base/rbac.yaml

# Create secrets (no defaults shipped — all values are required)
kubectl create secret generic kubevm-secrets \
  --from-literal=database-url="postgres://user:pass@host:5432/kubevm" \
  --from-literal=jwt-secret="$(openssl rand -base64 32)" \
  --from-literal=admin-password-hash="$(htpasswd -nbBC 12 '' 'YOUR_PASSWORD' | cut -d: -f2)" \
  -n kubevm-studio

# Apply RBAC (namespace-scoped Role, not ClusterRole)
kubectl apply -f k8s/base/rbac.yaml

# Apply NetworkPolicies (default-deny + explicit allow rules)
kubectl apply -f k8s/base/network-policies.yaml

# Deploy backend
kubectl apply -f k8s/base/backend-deployment.yaml
kubectl apply -f k8s/base/backend-service.yaml

# Deploy frontend (runs on port 8080 as non-root)
kubectl apply -f k8s/base/frontend-deployment.yaml
kubectl apply -f k8s/base/frontend-service.yaml

# Deploy ingress
kubectl apply -f k8s/base/ingress.yaml
```

### Method 3: Docker Compose (Development Only)

```bash
docker-compose up -d
```

## Production Configuration

### 1. Database Setup

#### External PostgreSQL

```yaml
# values-production.yaml
postgresql:
  enabled: false

backend:
  env:
    DATABASE_URL: "postgres://user:pass@production-db:5432/kubevm"
```

#### Managed PostgreSQL (Cloud)

```bash
# AWS RDS, Google Cloud SQL, Azure Database
helm install kubevm-studio ./charts/kubevm-studio \
  --set postgresql.enabled=false \
  --set backend.database.url="postgres://user:pass@rds-endpoint:5432/kubevm"
```

### 2. TLS Configuration

#### Using cert-manager

```yaml
ingress:
  enabled: true
  className: nginx
  annotations:
    cert-manager.io/cluster-issuer: "letsencrypt-prod"
  tls:
    - secretName: kubevm-studio-tls
      hosts:
        - kubevm.your-domain.com
```

#### Manual Certificates

```bash
kubectl create secret tls kubevm-studio-tls \
  --cert=path/to/cert.pem \
  --key=path/to/key.pem \
  -n kubevm-studio
```

### 3. Ingress Configuration

#### Nginx Ingress

```yaml
ingress:
  className: nginx
  annotations:
    nginx.ingress.kubernetes.io/proxy-body-size: "0"
    nginx.ingress.kubernetes.io/websocket-services: "kubevm-studio-backend"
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

### 1. RBAC Permissions

RBAC is **namespace-scoped by default** (Role + RoleBinding, not ClusterRole). The backend also enforces namespace scoping at the API level — all operations are restricted to the configured `DEFAULT_NAMESPACE`.

Review and customize permissions in `k8s/base/rbac.yaml`:

```yaml
# Already scoped to kubevm-studio namespace
apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata:
  name: kubevm-studio
  namespace: kubevm-studio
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
  name: kubevm-secrets
spec:
  secretStoreRef:
    name: vault-backend
    kind: SecretStore
  target:
    name: kubevm-secrets
  data:
  - secretKey: database-url
    remoteRef:
      key: kubevm/database-url
  - secretKey: jwt-secret
    remoteRef:
      key: kubevm/jwt-secret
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
  name: kubevm-backend-pdb
spec:
  minAvailable: 2
  selector:
    matchLabels:
      app: kubevm-backend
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
            - kubevm-studio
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

### 1. Prometheus ServiceMonitor

```yaml
apiVersion: monitoring.coreos.com/v1
kind: ServiceMonitor
metadata:
  name: kubevm-studio
spec:
  selector:
    matchLabels:
      app: kubevm-studio
  endpoints:
  - port: http
    path: /metrics
    interval: 30s
```

### 2. Grafana Dashboards

Import the provided Grafana dashboards from `docs/grafana/`:

```bash
kubectl create configmap kubevm-dashboard \
  --from-file=docs/grafana/dashboard.json \
  -n monitoring
```

### 3. Alerts

```yaml
apiVersion: monitoring.coreos.com/v1
kind: PrometheusRule
metadata:
  name: kubevm-studio-alerts
spec:
  groups:
  - name: kubevm-studio
    interval: 30s
    rules:
    - alert: KubeVMStudioDown
      expr: up{job="kubevm-studio"} == 0
      for: 5m
      annotations:
        summary: "KubeVM Studio is down"
```

## Backup and Disaster Recovery

### 1. Database Backups

```bash
# Using pg_dump
kubectl exec -it postgresql-0 -- pg_dump -U postgres kubevm > backup.sql

# Using Velero
velero backup create kubevm-backup --include-namespaces kubevm-studio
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
    REDIS_URL: "redis://kubevm-studio-redis-master:6379"
    CACHE_TTL: "300"
```

## Troubleshooting

### Common Issues

#### 1. Backend Can't Connect to Kubernetes

```bash
# Check RBAC permissions
kubectl auth can-i get virtualmachines --as=system:serviceaccount:kubevm-studio:kubevm-studio

# Check service account
kubectl get serviceaccount kubevm-studio -n kubevm-studio
```

#### 2. Database Connection Failures

```bash
# Test database connectivity
kubectl run -it --rm debug --image=postgres:16 --restart=Never -- \
  psql postgres://user:pass@host:5432/kubevm

# Check database logs
kubectl logs -n kubevm-studio postgresql-0
```

#### 3. WebSocket Connection Issues

Check ingress annotations for WebSocket support:

```yaml
nginx.ingress.kubernetes.io/websocket-services: "kubevm-studio-backend"
```

### Debugging Commands

```bash
# Check all resources
kubectl get all -n kubevm-studio

# View logs
kubectl logs -n kubevm-studio -l app=kubevm-backend --tail=100 -f

# Describe pod
kubectl describe pod -n kubevm-studio kubevm-backend-xxx

# Execute into pod
kubectl exec -it -n kubevm-studio kubevm-backend-xxx -- /bin/sh

# Check events
kubectl get events -n kubevm-studio --sort-by='.lastTimestamp'
```

## Upgrade Guide

### Helm Upgrade

```bash
helm upgrade kubevm-studio ./charts/kubevm-studio \
  --namespace kubevm-studio \
  --values values-production.yaml
```

### Rolling Update

```bash
kubectl set image deployment/kubevm-backend \
  backend=kubevm-studio-backend:v0.2.0 \
  -n kubevm-studio
```

### Database Migration

```bash
# Run migrations
kubectl exec -it kubevm-backend-xxx -- \
  /app/kubevm-studio-backend migrate
```

## Next Steps

- [Configure monitoring](docs/MONITORING.md)
- [Set up backups](docs/BACKUP.md)
- [Performance tuning](docs/PERFORMANCE.md)
- [Security audit](docs/SECURITY.md)
