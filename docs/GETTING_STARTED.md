# Getting Started with KubeVM Studio

This guide will help you get KubeVM Studio up and running in your environment.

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
   git clone https://github.com/your-org/kubevm-studio.git
   cd kubevm-studio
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
   - Backend API: http://localhost:8080

### Option 2: Deploy to Kubernetes

1. **Install KubeVirt** (if not already installed)
   ```bash
   export RELEASE=$(curl https://storage.googleapis.com/kubevirt-prow/release/kubevirt/kubevirt/stable.txt)
   kubectl apply -f https://github.com/kubevirt/kubevirt/releases/download/${RELEASE}/kubevirt-operator.yaml
   kubectl apply -f https://github.com/kubevirt/kubevirt/releases/download/${RELEASE}/kubevirt-cr.yaml
   ```

2. **Configure secrets**
   ```bash
   cp k8s/base/secrets.yaml.example k8s/base/secrets.yaml
   # Edit secrets.yaml with your values
   vim k8s/base/secrets.yaml
   ```

3. **Deploy KubeVM Studio**
   ```bash
   make deploy-dev
   ```

4. **Access the application**
   ```bash
   kubectl port-forward -n kubevm-studio svc/kubevm-frontend 3000:80
   ```
   Open http://localhost:3000

## Configuration

### Backend Configuration

Edit `backend/.env`:

```env
ENVIRONMENT=production
PORT=8080
DATABASE_URL=postgres://user:pass@host:5432/kubevm
JWT_SECRET=your-secret-key
KUBE_CONFIG_PATH=/path/to/kubeconfig
PROMETHEUS_URL=http://prometheus:9090
```

### Frontend Configuration

Edit `frontend/.env`:

```env
VITE_API_URL=http://localhost:8080
VITE_WS_URL=ws://localhost:8080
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
   curl -X POST http://localhost:8080/api/v1/vms \
     -H "Content-Type: application/json" \
     -d '{
       "name": "my-first-vm",
       "cpu": 2,
       "memory": "4Gi",
       "disk": "20Gi",
       "image": "ubuntu:22.04"
     }'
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
- Verify backend is running: `curl http://localhost:8080/health`
- Check CORS settings in backend
- Inspect browser console for errors

### VMs won't start
- Verify KubeVirt is running: `kubectl get vms -A`
- Check VM events: `kubectl describe vm <vm-name>`
- Ensure sufficient cluster resources

## Support

- GitHub Issues: https://github.com/your-org/kubevm-studio/issues
- Documentation: https://github.com/your-org/kubevm-studio/docs
