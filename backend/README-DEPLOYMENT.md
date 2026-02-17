# KubeVM Studio Backend - Quick Start

## 🚀 Fastest Way to Run

### Option 1: Run Locally (Fastest for Development)

```bash
# 1. Run the binary
./target/release/kubevm-studio-backend

# 2. Test it
curl http://localhost:8080/health
```

### Option 2: Docker (Good for Testing)

```bash
# Build and run
./scripts/build-docker.sh
docker run -p 8080:8080 \
  -e JWT_SECRET=my-secret \
  -v ~/.kube/config:/root/.kube/config:ro \
  kubevm-studio:latest
```

### Option 3: Kubernetes (Production)

```bash
# Deploy to your cluster
./scripts/deploy-k8s.sh

# Access the service
kubectl -n kubevm-studio port-forward svc/kubevm-studio-backend 8080:8080
```

## 📚 Full Documentation

- **Deployment Guide**: `deployment-guide.md` - Comprehensive deployment options
- **API Reference**: All 35 endpoints documented in code
- **Architecture**: See `IMPLEMENTATION_COMPLETE.md`

## 🧪 Testing

```bash
# Run API tests
./scripts/test-api.sh

# Test individual endpoints
curl http://localhost:8080/health
curl http://localhost:8080/api/v1/vms
curl -X POST http://localhost:8080/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"admin"}'
```

## 🔧 Development

```bash
# Setup development environment
./scripts/setup-dev.sh

# Run in debug mode
cargo run

# Run tests
cargo test

# Build release
cargo build --release
```

## 🌟 Quick Examples

### Create a VM
```bash
curl -X POST http://localhost:8080/api/v1/vms \
  -H "Content-Type: application/json" \
  -d '{
    "name": "test-vm",
    "cpu": 2,
    "memory": "2Gi",
    "disk": "10Gi",
    "image": "quay.io/containerdisks/ubuntu:22.04"
  }'
```

### Get Cluster Metrics
```bash
curl http://localhost:8080/api/v1/metrics/cluster
```

### Trigger AI Auto-Heal
```bash
curl -X POST http://localhost:8080/api/v1/ai/heal/my-vm
```

### Connect to Console (WebSocket)
```javascript
const ws = new WebSocket('ws://localhost:8080/api/v1/vms/my-vm/console?type=vnc');
ws.onmessage = (event) => console.log(JSON.parse(event.data));
```

## 🔐 Security

**Important**: Change the JWT secret in production!

```bash
# Generate a secure secret
openssl rand -base64 32

# Use it as JWT_SECRET environment variable
export JWT_SECRET="your-generated-secret"
```

## 📊 Features

- ✅ Complete VM lifecycle management (create, start, stop, delete, clone, snapshot)
- ✅ Real-time metrics from Prometheus
- ✅ JWT authentication with RBAC
- ✅ Network and storage management
- ✅ AI-powered auto-healing
- ✅ Console access (VNC/Serial WebSocket)
- ✅ Health checks and monitoring
- ✅ Production-ready with 35+ API endpoints

## 🆘 Troubleshooting

### Cannot connect to Kubernetes
```bash
# Check kubeconfig
kubectl cluster-info

# Set explicitly
export KUBE_CONFIG_PATH=~/.kube/config
```

### Prometheus not available
```bash
# Set Prometheus URL
export PROMETHEUS_URL=http://your-prometheus:9090

# Or disable by using default (will use mock data)
```

### Authentication errors
```bash
# Make sure JWT_SECRET is set
export JWT_SECRET=your-secret-key

# Test login
curl -X POST http://localhost:8080/api/v1/auth/login \
  -d '{"username":"admin","password":"admin"}'
```

## 📖 More Information

- Full deployment guide: `deployment-guide.md`
- Implementation details: `IMPLEMENTATION_COMPLETE.md`
- Source code: `src/` directory

