# Ragnarok - Quick Start Guide

Get Ragnarok running in 5 minutes!

## Prerequisites Check

```bash
# Verify you have these installed
docker --version
kubectl version --client
cargo --version  # Optional for local backend dev
node --version   # Optional for local frontend dev
```

## Option 1: Docker Compose (Fastest - Local Development)

```bash
# 1. Clone and setup
git clone https://github.com/zyvorai/ragnarok.git
cd ragnarok
make setup

# 2. Start everything
make dev

# 3. Access the UI
# Open http://localhost:3000 in your browser
```

That's it! You now have Ragnarok running locally with a connection to your Kubernetes cluster.

## Option 2: Deploy to Kubernetes

```bash
# 1. Ensure KubeVirt is installed
kubectl get kubevirt -A
# If not installed, run:
# export RELEASE=$(curl https://storage.googleapis.com/kubevirt-prow/release/kubevirt/kubevirt/stable.txt)
# kubectl apply -f https://github.com/kubevirt/kubevirt/releases/download/${RELEASE}/kubevirt-operator.yaml
# kubectl apply -f https://github.com/kubevirt/kubevirt/releases/download/${RELEASE}/kubevirt-cr.yaml

# 2. Clone and configure
git clone https://github.com/zyvorai/ragnarok.git
cd ragnarok

# 3. Create secrets (no defaults shipped — you must set real values)
kubectl create namespace ragnarok
kubectl create secret generic ragnarok-secrets \
  --from-literal=jwt-secret="$(openssl rand -base64 32)" \
  --from-literal=admin-password-hash="$(htpasswd -nbBC 12 '' "${ADMIN_PASSWORD:?set ADMIN_PASSWORD}" | cut -d: -f2)" \
  -n ragnarok

# 4. Deploy (includes NetworkPolicies and namespace-scoped RBAC)
make deploy-dev

# 5. Access via port-forward
kubectl port-forward -n ragnarok svc/ragnarok-frontend 3000:80  # service port 80 maps to container 5010

# Open http://localhost:3000
```

## Create Your First VM

### Method 1: Using the UI

1. Go to http://localhost:3000
2. Click "Create VM" button
3. Fill in the form:
   - **Name**: `test-vm`
   - **CPU**: 2
   - **Memory**: 4Gi
   - **Image**: ubuntu:22.04
4. Click "Create"

### Method 2: Using kubectl

```bash
kubectl apply -f k8s/examples/ubuntu-vm.yaml
```

### Method 3: Using the API

```bash
curl -X POST http://localhost:5010/api/v1/vms \
  -H "Content-Type: application/json" \
  -d '{
    "name": "test-vm",
    "cpu": 2,
    "memory": "4Gi",
    "disk": "20Gi",
    "image": "ubuntu:22.04"
  }'
```

## Common Commands

```bash
# View all VMs
kubectl get vms -A

# View VM details
kubectl describe vm test-vm

# Start a VM (via API)
curl -X POST http://localhost:5010/api/v1/vms/test-vm/start

# Stop a VM (via API)
curl -X POST http://localhost:5010/api/v1/vms/test-vm/stop

# View logs
make logs-backend    # Backend logs
make logs-frontend   # Frontend logs

# Stop everything
make dev-down        # Docker Compose
```

## Accessing VM Console

1. In the UI, navigate to your VM
2. Click "Open Console"
3. You'll get a web-based terminal connected to your VM

## Troubleshooting

### "Cannot connect to backend"
```bash
# Check backend is running
curl http://localhost:5010/health

# Should return: {"status":"healthy","version":"0.1.0"}
```

### "Kubernetes connection failed"
```bash
# Verify kubectl works
kubectl get nodes

# Check kubeconfig is accessible
echo $KUBECONFIG

# In Docker Compose, ensure ~/.kube/config is mounted
```

### "VMs won't start"
```bash
# Check KubeVirt is running
kubectl get pods -n kubevirt

# Check VM status
kubectl get vms -A
kubectl describe vm <vm-name>
```

## Explore New v0.3.0 Features

### State Intelligence - Understand VM States
```bash
# Find out WHY a VM is pending, failing, or stuck
curl http://localhost:5010/api/v1/vms/test-vm/state
# Returns: state explanation, contributing events, and recommendations
```

### Root Cause Analysis
```bash
# Get deep diagnosis with event chain timeline
curl http://localhost:5010/api/v1/vms/test-vm/root-cause
# Returns: event chain, pod diagnosis, node diagnosis, storage diagnosis
```

### Security Scanning
```bash
# Check a single VM's security score (0-100)
curl http://localhost:5010/api/v1/vms/test-vm/security

# Get cluster-wide security report
curl http://localhost:5010/api/v1/security/report
```

Or visit **http://localhost:3000/security** in the UI for the full Security & Compliance dashboard.

### VM Topology Visualization
```bash
# Get VM relationship graph (VM → Node → PVC → StorageClass → Network)
curl http://localhost:5010/api/v1/vms/test-vm/topology

# Get cluster-wide topology
curl http://localhost:5010/api/v1/topology
```

In the UI, navigate to any VM and open the **Topology** tab for an interactive React Flow graph.

### Live Migration
```bash
# Trigger a live migration
curl -X POST http://localhost:5010/api/v1/vms/test-vm/migrate

# Check migration status (phase, progress, bandwidth, ETA)
curl http://localhost:5010/api/v1/migrations

# Cancel a migration
curl -X DELETE http://localhost:5010/api/v1/migrations/migration-name
```

### Change Tracking & Drift Detection
```bash
# View change history
curl http://localhost:5010/api/v1/vms/test-vm/changes

# Set a baseline for drift detection
curl -X POST http://localhost:5010/api/v1/vms/test-vm/baseline

# Check for configuration drift
curl http://localhost:5010/api/v1/vms/test-vm/drift
```

### Guest Agent Info
```bash
# Get OS info, filesystem usage, logged-in users (requires QEMU Guest Agent)
curl http://localhost:5010/api/v1/vms/test-vm/guest
```

### Network Deep Debugging
```bash
# Interface diagnostics, DNS config, issue detection
curl http://localhost:5010/api/v1/vms/test-vm/network-debug
```

### Storage Intelligence
```bash
# Volume analysis, PVC health scoring, snapshot lineage
curl http://localhost:5010/api/v1/vms/test-vm/storage-intelligence
```

### Capacity Planning
```bash
# CPU/memory exhaustion forecasts and growth rate analysis
curl http://localhost:5010/api/v1/metrics/capacity
```

### Bulk Operations
```bash
# Batch start/stop/restart/delete multiple VMs
curl -X POST http://localhost:5010/api/v1/vms/bulk \
  -H "Content-Type: application/json" \
  -d '{
    "action": "stop",
    "vm_ids": ["vm-1", "vm-2", "vm-3"]
  }'
```

In the UI, use multi-select checkboxes on the VM list page and the floating action bar.

### Incident War Room
```bash
# List active incidents with correlation
curl http://localhost:5010/api/v1/incidents
```

Visit **http://localhost:3000/incidents** for the full Incident War Room UI.

### Plugin Management
```bash
# List plugins
curl http://localhost:5010/api/v1/plugins

# Register a plugin
curl -X POST http://localhost:5010/api/v1/plugins \
  -H "Content-Type: application/json" \
  -d '{"name": "my-plugin", "version": "1.0.0", "description": "My custom plugin"}'

# Toggle enable/disable
curl -X POST http://localhost:5010/api/v1/plugins/plugin-id/toggle
```

Visit **http://localhost:3000/plugins** for the Plugin Management UI.

### Developer Mode
In the UI, navigate to any VM and open the **Developer** tab to view:
- Raw YAML spec of the VirtualMachine resource
- Virt-launcher pod details and logs

```bash
# Get raw VM YAML
curl http://localhost:5010/api/v1/vms/test-vm/yaml

# Get virt-launcher pod details
curl http://localhost:5010/api/v1/vms/test-vm/pod
```

---

## What's Next?

- [Complete Documentation](docs/GETTING_STARTED.md)
- [Architecture Guide](docs/ARCHITECTURE.md)
- [API Documentation](docs/API.md)
- [Contributing Guide](CONTRIBUTING.md)

## Quick Reference

| Component | URL | Purpose |
|-----------|-----|---------|
| Frontend | http://localhost:3000 | Web UI |
| Backend API | http://localhost:5010 | REST API |
| Health Check | http://localhost:5010/health | Backend health |
| App Metrics | http://localhost:5010/metrics | Prometheus metrics |
| Cluster Metrics | http://localhost:5010/api/v1/metrics/cluster | Cluster metrics |
| Audit Log | http://localhost:5010/api/v1/audit | Mutation audit trail |
| Security | http://localhost:3000/security | Security & Compliance dashboard |
| Incidents | http://localhost:3000/incidents | Incident War Room |
| Plugins | http://localhost:3000/plugins | Plugin Management |

## Authentication Setup

Ragnarok requires explicit credential configuration — no default passwords are shipped.

### Development (quick start)
```bash
# Generate a bcrypt hash for your admin password
HASH=$(htpasswd -nbBC 12 '' 'your-password' | cut -d: -f2)

# Set in .env or export directly
export RAGNAROK_ADMIN_PASSWORD_HASH="$HASH"
export JWT_SECRET=$(openssl rand -base64 32)
```

### Production
```bash
# Multiple users (comma-separated: user:bcrypt_hash:email:role)
export RAGNAROK_USERS="admin:$2b$12$...:admin@example.com:Admin,dev:$2b$12$...:dev@example.com:Developer"
export JWT_SECRET=$(openssl rand -base64 32)
```

See [Deployment Guide](docs/DEPLOYMENT.md) for full security setup.

## Resource Requirements

**Minimum:**
- 2 CPU cores
- 4GB RAM
- 20GB disk

**Recommended:**
- 4+ CPU cores
- 8GB+ RAM
- 50GB+ disk

## Next Steps After Setup

1. ✅ Explore the dashboard
2. ✅ Create a test VM
3. ✅ Try the web console
4. ✅ Check the metrics
5. ✅ View VM topology (Topology tab)
6. ✅ Run a security scan (/security page)
7. ✅ Explore the Diagnosis tab for root cause analysis
8. ✅ Try bulk operations on the VM list page
9. ✅ Check capacity planning forecasts on the dashboard
10. ✅ View VM events in the Events tab
11. ✅ Check the audit log at /api/v1/audit
12. ✅ Verify app metrics at /metrics
13. ✅ Read the architecture docs
14. ✅ Set up CI/CD for your environment

Happy VM managing! 🚀
