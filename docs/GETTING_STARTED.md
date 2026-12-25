# Getting Started with Ragnarok

This guide will help you get Ragnarok up and running in your environment.

## Prerequisites

### Required
- Kubernetes cluster 1.28+
- kubectl configured to access your cluster
- KubeVirt installed on your cluster
- Docker (for building images)

### Optional but Recommended
- Cilium for advanced networking
- Prometheus for metrics
- cert-manager for TLS certificates
- Ingress controller (nginx recommended)

## Installation

### Option 1: Local Development with Docker Compose

1. **Clone the repository**
   ```bash
   git clone https://github.com/zyvorai/ragnarok.git
   cd ragnarok
   ```

2. **Run setup script**
   ```bash
   make setup
   ```

3. **Start the application**
   ```bash
   make dev
   ```

4. **Access the UI**
   - Frontend: http://localhost:3000
   - Backend API: http://localhost:5010

### Option 2: Deploy to Kubernetes

1. **Install KubeVirt** (if not already installed)
   ```bash
   export RELEASE=$(curl https://storage.googleapis.com/kubevirt-prow/release/kubevirt/kubevirt/stable.txt)
   kubectl apply -f https://github.com/kubevirt/kubevirt/releases/download/${RELEASE}/kubevirt-operator.yaml
   kubectl apply -f https://github.com/kubevirt/kubevirt/releases/download/${RELEASE}/kubevirt-cr.yaml
   ```

2. **Create secrets** (no defaults shipped — must set real values)
   ```bash
   kubectl create namespace ragnarok
   kubectl create secret generic ragnarok-secrets \
     --from-literal=jwt-secret="$(openssl rand -base64 32)" \
     --from-literal=admin-password-hash="$(htpasswd -nbBC 12 '' "${ADMIN_PASSWORD:?set ADMIN_PASSWORD}" | cut -d: -f2)" \
     -n ragnarok
   ```

3. **Deploy Ragnarok**
   ```bash
   make deploy-dev
   ```

4. **Access the application**
   ```bash
   kubectl port-forward -n ragnarok svc/ragnarok-frontend 3000:80  # port 80 maps to container 5010
   ```
   Open http://localhost:3000

## Configuration

### Backend Configuration

Copy `.env.example` to `.env` and configure:

```bash
cp .env.example .env
```

Required environment variables:

```env
ENVIRONMENT=production              # "development" or "production"
PORT=5010
JWT_SECRET=                         # Required: openssl rand -base64 32
RAGNAROK_ADMIN_PASSWORD_HASH=         # Required: bcrypt hash of admin password
# Or for multiple users:
# RAGNAROK_USERS=admin:$2b$12$...:admin@co.com:Admin,dev:$2b$12$...:dev@co.com:Developer
DATABASE_URL=sqlite:ragnarok.db?mode=rwc              # SQLite (default)
KUBE_CONFIG_PATH=/path/to/kubeconfig                # Optional, inferred if omitted
PROMETHEUS_URL=http://prometheus:9090
RAGNAROK_RATE_LIMIT_PER_MINUTE=120     # Global rate limit (requests/min per IP)
RAGNAROK_SHUTDOWN_TIMEOUT=30            # Graceful shutdown timeout in seconds
```

**Note:** `JWT_SECRET` is **required** in non-development environments. In development mode, `JWT_SECRET` auto-generates a random value and `DATABASE_URL` defaults to a local SQLite file.

### Frontend Configuration

Edit `frontend/.env`:

```env
VITE_API_URL=http://localhost:5010
VITE_WS_URL=ws://localhost:5010
```

## Creating Your First VM

1. **Using the UI:**
   - Navigate to "Virtual Machines"
   - Click "Create VM"
   - Fill in the form:
     - Name: `my-first-vm`
     - CPU: 2
     - Memory: 4Gi
     - Disk: 20Gi
     - Image: ubuntu:22.04
   - Click "Create"

2. **Using kubectl:**
   ```bash
   kubectl apply -f k8s/examples/ubuntu-vm.yaml
   ```

3. **Using the API:**
   ```bash
   curl -X POST http://localhost:5010/api/v1/vms \
     -H "Content-Type: application/json" \
     -d '{
       "name": "my-first-vm",
       "cpu": 2,
       "memory": "4Gi",
       "disk": "20Gi",
       "image": "ubuntu:22.04"
     }'
   ```

## Exploring Advanced Features (v0.3.0)

Once you have a VM running, try the new advanced features.

### State Intelligence

Check why a VM is in a particular state:
```bash
curl http://localhost:5010/api/v1/vms/my-first-vm/state \
  -H "Authorization: Bearer $TOKEN"
```

### Root Cause Analysis

When a VM is unhealthy, get automated diagnostics:
```bash
curl http://localhost:5010/api/v1/vms/my-first-vm/root-cause \
  -H "Authorization: Bearer $TOKEN"
```

### VM Topology

See how your VM relates to pods, nodes, and volumes:
```bash
curl http://localhost:5010/api/v1/vms/my-first-vm/topology \
  -H "Authorization: Bearer $TOKEN"
```

### Live Migration

Migrate a running VM to another node:
```bash
curl -X POST http://localhost:5010/api/v1/vms/my-first-vm/migrate \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"target_node": "worker-2"}'

# Track migration progress
curl http://localhost:5010/api/v1/migrations \
  -H "Authorization: Bearer $TOKEN"
```

### Security Scan

Run a security scan on your VM:
```bash
curl http://localhost:5010/api/v1/vms/my-first-vm/security \
  -H "Authorization: Bearer $TOKEN"

# Get cluster-wide security report
curl http://localhost:5010/api/v1/security/report \
  -H "Authorization: Bearer $TOKEN"
```

### Guest Agent Info

Get guest OS details (requires QEMU guest agent installed in the VM):
```bash
curl http://localhost:5010/api/v1/vms/my-first-vm/guest \
  -H "Authorization: Bearer $TOKEN"
```

### Network Debug

Diagnose network issues:
```bash
curl http://localhost:5010/api/v1/vms/my-first-vm/network-debug \
  -H "Authorization: Bearer $TOKEN"
```

### Change Tracking & Drift

Set a baseline and detect configuration drift:
```bash
# Set baseline
curl -X POST http://localhost:5010/api/v1/vms/my-first-vm/baseline \
  -H "Authorization: Bearer $TOKEN"

# Check for drift later
curl http://localhost:5010/api/v1/vms/my-first-vm/drift \
  -H "Authorization: Bearer $TOKEN"

# View change history
curl http://localhost:5010/api/v1/vms/my-first-vm/changes \
  -H "Authorization: Bearer $TOKEN"
```

### Dev Mode

View raw YAML and virt-launcher pod details:
```bash
# Raw KubeVirt YAML
curl http://localhost:5010/api/v1/vms/my-first-vm/yaml \
  -H "Authorization: Bearer $TOKEN"

# Virt-launcher pod details
curl http://localhost:5010/api/v1/vms/my-first-vm/pod \
  -H "Authorization: Bearer $TOKEN"
```

### Bulk Operations

Perform actions on multiple VMs at once:
```bash
curl -X POST http://localhost:5010/api/v1/vms/bulk \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"action": "restart", "vm_names": ["vm-1", "vm-2", "vm-3"]}'
```

### Capacity Planning

Check cluster capacity forecasts:
```bash
curl http://localhost:5010/api/v1/metrics/capacity \
  -H "Authorization: Bearer $TOKEN"
```

### Incidents

View active incidents (node failures, storage issues):
```bash
curl http://localhost:5010/api/v1/incidents \
  -H "Authorization: Bearer $TOKEN"
```

### Plugin System

Manage plugins:
```bash
# List plugins
curl http://localhost:5010/api/v1/plugins \
  -H "Authorization: Bearer $TOKEN"

# Register a custom plugin
curl -X POST http://localhost:5010/api/v1/plugins \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"id": "my-plugin", "name": "My Plugin", "version": "1.0.0", "enabled": true}'
```

## New in v0.4.0

### Pagination

All list endpoints now support pagination:
```bash
curl "http://localhost:5010/api/v1/vms?page=1&per_page=10" \
  -H "Authorization: Bearer $TOKEN"
```

### VM Events

View Kubernetes events for a VM:
```bash
curl http://localhost:5010/api/v1/vms/my-vm/events \
  -H "Authorization: Bearer $TOKEN"
```

Also available as the "Events" tab in the VM detail page.

### Audit Log

View all mutation operations:
```bash
curl "http://localhost:5010/api/v1/audit?limit=20" \
  -H "Authorization: Bearer $TOKEN"
```

### Prometheus Metrics

Application metrics are exported at `/metrics` (unauthenticated):
```bash
curl http://localhost:5010/metrics
```

### Request Tracing

All responses include an `X-Request-Id` header for request correlation:
```bash
curl -i http://localhost:5010/health
# X-Request-Id: 550e8400-e29b-41d4-a716-446655440000
```

## Next Steps

- [Architecture Overview](ARCHITECTURE.md)
- [API Documentation](API.md)
- [Deployment Guide](DEPLOYMENT.md)
- [Contributing Guidelines](../CONTRIBUTING.md)

## Troubleshooting

### Backend won't start
- Check Kubernetes connectivity: `kubectl cluster-info`
- Verify KubeVirt is installed: `kubectl get kubevirt -A`
- Check logs: `make logs-backend`

### Frontend won't connect
- Verify backend is running: `curl http://localhost:5010/health`
- Check CORS settings in backend
- Inspect browser console for errors

### VMs won't start
- Verify KubeVirt is running: `kubectl get vms -A`
- Check VM events: `kubectl describe vm <vm-name>`
- Ensure sufficient cluster resources

## Support

- GitHub Issues: https://github.com/zyvorai/ragnarok/issues
- Documentation: https://github.com/zyvorai/ragnarok/docs
