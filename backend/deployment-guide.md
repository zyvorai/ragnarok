# Ragnarok - Kubernetes Deployment Guide

Ragnarok runs exclusively on Kubernetes with KubeVirt. No systemd or standalone deployment.

## Quick Deploy

```bash
# One command deploy to a remote server with k3s
./scripts/deploy-prod.sh <host> <user>
./scripts/deploy-prod.sh <host> <ssh-user>
```

**Credentials**: `admin` / a randomly generated password, printed once at the end of the deploy and saved to `~/.ragnarok/deploy-<host>.env` (never a fixed default — see [`scripts/deploy-prod.sh`](../scripts/deploy-prod.sh))

## Manual Kubernetes Deployment

### Prerequisites
- Kubernetes cluster with KubeVirt installed
- `kubectl` configured
- `virtctl` installed (for VM console access)
- Container runtime (podman or docker)

### 1. Build Images

```bash
# Build backend
cd backend && cargo build --release

# Build frontend
cd frontend && npm ci && npm run build

# Build container images
podman build -t ragnarok-backend:0.2.0 backend/
podman build -t ragnarok-frontend:0.2.0 frontend/

# For k3s: import into containerd
podman save ragnarok-backend:0.2.0 | sudo k3s ctr -n k8s.io images import -
podman save ragnarok-frontend:0.2.0 | sudo k3s ctr -n k8s.io images import -
```

### 2. Deploy

```bash
# Namespace + RBAC
kubectl apply -f k8s/base/namespace.yaml
kubectl apply -f k8s/base/rbac.yaml

# Create secrets — generate a real admin password, don't hardcode one
ADMIN_PASS="$(openssl rand -base64 24)"
echo "Save this admin password now: ${ADMIN_PASS}"
kubectl create secret generic ragnarok-secrets \
  --from-literal=jwt-secret="$(openssl rand -base64 32)" \
  --from-literal=admin-password-hash="$(htpasswd -nbBC 12 '' "${ADMIN_PASS}" | cut -d: -f2)" \
  --from-literal=database-url="sqlite:/app/data/ragnarok.db?mode=rwc" \
  -n ragnarok

# Deploy backend + frontend
kubectl apply -f k8s/base/backend-deployment.yaml
kubectl apply -f k8s/base/backend-service.yaml
kubectl apply -f k8s/base/frontend-deployment.yaml
kubectl apply -f k8s/base/frontend-service.yaml

# Check
kubectl get pods -n ragnarok
```

### 3. Access

```
Frontend: http://<node-ip>:30061
Backend:  http://<node-ip>:30062
Login:    admin / <the ADMIN_PASS generated above — save it, it's not shown again>
```

## Deployment Scripts

| Script | Purpose |
|--------|---------|
| `scripts/deploy-prod.sh` | Production deploy: builds on remote, strips source, k8s deploy |
| `scripts/deploy-remote.sh` | Wrapper → `deploy-all-remote.sh`: rsync, optional `--with-deps`, build, images, k8s, then removes checkout (VMRogue-style) |
| `scripts/ragnarok.sh` | Local cluster: install/deploy/remove/demo/test/logs |

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `ENVIRONMENT` | `development` | `development` or `production` |
| `PORT` | `5010` | HTTP port |
| `JWT_SECRET` | dev-random | JWT signing key (**required in production**) |
| `DATABASE_URL` | `sqlite:ragnarok.db?mode=rwc` | SQLite database path |
| `RAGNAROK_ADMIN_PASSWORD_HASH` | - | bcrypt hash for admin user |
| `PROMETHEUS_URL` | `http://prometheus-operated.monitoring:9090` | Prometheus URL |
| `DEFAULT_NAMESPACE` | `default` | Default K8s namespace for VMs |
| `CORS_ORIGINS` | `http://localhost:3000` | Allowed CORS origins |
| `RAGNAROK_LOG_LEVEL` | `info` | Log level |
| `RAGNAROK_RATE_LIMIT_PER_MINUTE` | `120` | API rate limit per IP |

## RBAC Permissions

The `ragnarok` service account requires:

| Resource | Verbs | Purpose |
|----------|-------|---------|
| `virtualmachines` | full CRUD | VM management |
| `virtualmachineinstances` | full CRUD | VM instance tracking |
| `virtualmachineinstances/{console,vnc,guestosinfo,filesystemlist,userlist}` | get | Console + guest agent |
| `virtualmachines/{start,stop,restart,addvolume,removevolume}` | get, update, put | VM lifecycle + hot-plug |
| `virtualmachineinstances/{pause,unpause}` | get, update, put | Pause/resume |
| `virtualmachineinstancemigrations` | full CRUD | Live migration |
| `virtualmachinesnapshots`, `virtualmachinerestores` | full CRUD | Snapshots |
| `datavolumes` | full CRUD | Disk imports |
| `persistentvolumeclaims` | full CRUD | Storage |
| `pods`, `pods/log` | get, list, watch | Diagnostics |
| `nodes` | get, list, watch | Topology, capacity |
| `events` | get, list, watch | State intelligence |
| `storageclasses` | get, list | Storage info |
| `metrics.k8s.io/nodes,pods` | get, list | Resource metrics |

## Health Checks

- `GET /health` — Liveness (always returns 200 if process is alive)
- `GET /ready` — Readiness (checks K8s API + SQLite connectivity)
- `GET /metrics` — Prometheus metrics

## Updating

```bash
# Rebuild and redeploy
./scripts/deploy-prod.sh <host> <ssh-user>

# Or manually
kubectl -n ragnarok set image deployment/ragnarok-backend backend=ragnarok-backend:0.3.0
kubectl -n ragnarok rollout status deployment/ragnarok-backend
```

## Troubleshooting

```bash
# Check pods
kubectl get pods -n ragnarok

# Backend logs
kubectl logs -n ragnarok -l app=ragnarok-backend -f --tail=50

# RBAC check
kubectl auth can-i get virtualmachines \
  --as=system:serviceaccount:ragnarok:ragnarok

# Console check
virtctl console <vm-name> -n default

# Database check
curl http://<node-ip>:30062/ready | python3 -m json.tool
```
