# KubeVM Studio - Quick Start Guide

Get KubeVM Studio running in 5 minutes!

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
git clone https://github.com/your-org/kubevm-studio.git
cd kubevm-studio
make setup

# 2. Start everything
make dev

# 3. Access the UI
# Open http://localhost:3000 in your browser
```

That's it! You now have KubeVM Studio running locally with a connection to your Kubernetes cluster.

## Option 2: Deploy to Kubernetes

```bash
# 1. Ensure KubeVirt is installed
kubectl get kubevirt -A
# If not installed, run:
# export RELEASE=$(curl https://storage.googleapis.com/kubevirt-prow/release/kubevirt/kubevirt/stable.txt)
# kubectl apply -f https://github.com/kubevirt/kubevirt/releases/download/${RELEASE}/kubevirt-operator.yaml
# kubectl apply -f https://github.com/kubevirt/kubevirt/releases/download/${RELEASE}/kubevirt-cr.yaml

# 2. Clone and configure
git clone https://github.com/your-org/kubevm-studio.git
cd kubevm-studio

# 3. Create secrets
cp k8s/base/secrets.yaml.example k8s/base/secrets.yaml
# Edit with your values (or use defaults for testing)
vim k8s/base/secrets.yaml

# 4. Deploy
make deploy-dev

# 5. Access via port-forward
kubectl port-forward -n kubevm-studio svc/kubevm-frontend 3000:80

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
curl -X POST http://localhost:8080/api/v1/vms \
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
curl -X POST http://localhost:8080/api/v1/vms/test-vm/start

# Stop a VM (via API)
curl -X POST http://localhost:8080/api/v1/vms/test-vm/stop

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
curl http://localhost:8080/health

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

## What's Next?

- [Complete Documentation](docs/GETTING_STARTED.md)
- [Architecture Guide](docs/ARCHITECTURE.md)
- [API Documentation](docs/API.md)
- [Contributing Guide](CONTRIBUTING.md)

## Quick Reference

| Component | URL | Purpose |
|-----------|-----|---------|
| Frontend | http://localhost:3000 | Web UI |
| Backend API | http://localhost:8080 | REST API |
| Health Check | http://localhost:8080/health | Backend health |
| Metrics | http://localhost:8080/api/v1/metrics/cluster | Cluster metrics |

## Default Credentials

In development mode, authentication is minimal. For production:
- Set `JWT_SECRET` in `.env`
- Configure proper authentication
- Enable RBAC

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
5. ✅ Read the architecture docs
6. ✅ Set up CI/CD for your environment

Happy VM managing! 🚀
