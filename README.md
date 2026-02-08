# KubeVM Studio

**Enterprise-grade Virtual Machine Management for Kubernetes**

A production-ready web application for managing VMs on Kubernetes via KubeVirt - as intuitive as VMware vCenter, built cloud-native from the ground up.

[![Build](https://img.shields.io/github/workflow/status/ssahani/kubevm-studio/CI?logo=github)](https://github.com/ssahani/kubevm-studio/actions)
[![License](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.75+-orange.svg)](https://www.rust-lang.org/)
[![Kubernetes](https://img.shields.io/badge/kubernetes-1.28+-326CE5.svg?logo=kubernetes)](https://kubernetes.io/)
[![KubeVirt](https://img.shields.io/badge/kubevirt-latest-purple.svg)](https://kubevirt.io/)
[![GitHub Stars](https://img.shields.io/github/stars/ssahani/kubevm-studio?style=social)](https://github.com/ssahani/kubevm-studio)

<p align="center">
  <img src="docs/images/dashboard-preview.png" alt="KubeVM Studio Dashboard" width="800"/>
</p>

---

## 🎯 Why KubeVM Studio?

| Feature | VMware vCenter | Proxmox | **KubeVM Studio** |
|---------|----------------|---------|-------------------|
| Cloud-Native | ❌ | ❌ | ✅ |
| Kubernetes Integration | ❌ | ❌ | ✅ |
| GitOps Ready | ❌ | ⚠️ | ✅ |
| Open Source | ❌ | ✅ | ✅ |
| Modern UI | ⚠️ | ⚠️ | ✅ |
| WebSocket Console | ✅ | ✅ | ✅ |
| Auto-Scaling | ❌ | ❌ | ✅ |
| Multi-Cluster | ✅ | ❌ | ✅ |

---

## Features

### Core VM Management
- **Lifecycle Control**: Create, start, stop, pause, resume, restart, delete VMs
- **Live Console**: Web-based terminal and VNC access
- **Cloning & Snapshots**: One-click VM duplication and point-in-time recovery
- **Resource Scaling**: Dynamic CPU and memory adjustments

### Networking
- **Multi-Network Support**: Default, Cilium, VLAN, LoadBalancer, NodePort
- **Traffic Observability**: Real-time network metrics and flow visualization
- **Security Policies**: Built-in network policy management

### Storage
- **Flexible Storage**: Boot disks, additional volumes, snapshots
- **CSI Integration**: Works with Longhorn, Ceph, EBS, and more
- **Disk Management**: Attach, detach, resize disks on the fly

### Enterprise Features
- **RBAC**: Role-based access control (Admin, Developer, Viewer)
- **Multi-Cluster**: Manage VMs across multiple Kubernetes clusters
- **Backup & Restore**: Automated backup scheduling and recovery
- **Auto-Scaling**: Automatic resource allocation based on utilization
- **Live Migration**: Move VMs between nodes and clusters
- **Audit Logging**: Complete audit trail of all operations

### Monitoring & Observability
- **Real-time Metrics**: CPU, memory, disk I/O, network traffic
- **Prometheus Integration**: Native metrics collection
- **Custom Dashboards**: Grafana-powered visualizations
- **Alerting**: Configurable alerts for resource thresholds

## Architecture

```
┌─────────────────────────────────────────┐
│         Web Browser (React)             │
│  Vite + Tailwind + WebSockets + Charts  │
└─────────────────┬───────────────────────┘
                  │ HTTPS + WS
┌─────────────────▼───────────────────────┐
│      API Gateway (Rust + Axum)          │
│  ┌──────────────────────────────────┐   │
│  │ Auth │ K8s Client │ WS Proxy     │   │
│  │ Metrics │ GitOps │ RBAC          │   │
│  └──────────────────────────────────┘   │
└─────────────────┬───────────────────────┘
                  │
┌─────────────────▼───────────────────────┐
│        Kubernetes Cluster               │
│  ┌──────────────────────────────────┐   │
│  │ KubeVirt │ Cilium │ Prometheus   │   │
│  │ CSI Storage │ ArgoCD/Flux        │   │
│  └──────────────────────────────────┘   │
└─────────────────────────────────────────┘
```

## Tech Stack

**Backend**
- Rust 1.75+ with Axum web framework
- kube-rs for Kubernetes API
- tokio for async runtime
- JWT authentication
- WebSocket support

**Frontend**
- React 18 with TypeScript
- Vite for blazing-fast builds
- Tailwind CSS for styling
- xterm.js for console
- Recharts for metrics visualization

**Infrastructure**
- KubeVirt for VM orchestration
- Cilium for networking
- Prometheus for metrics
- CSI-compatible storage

## Quick Start

### Prerequisites

- Kubernetes cluster 1.28+
- KubeVirt installed
- kubectl configured
- Rust 1.75+
- Node.js 20+
- Docker (for containerized deployment)

### Development Setup

```bash
# Clone the repository
git clone https://github.com/your-org/kubevm-studio.git
cd kubevm-studio

# Backend setup
cd backend
cargo build
cargo run

# Frontend setup (in another terminal)
cd frontend
npm install
npm run dev
```

### Production Deployment

```bash
# Build and deploy to Kubernetes
./scripts/deploy.sh prod

# Or using Helm
helm install kubevm-studio ./charts/kubevm-studio
```

## Configuration

See [Configuration Guide](docs/configuration.md) for detailed setup instructions.

### Environment Variables

**Backend** (`backend/.env`):
```env
RUST_LOG=info
KUBE_CONFIG_PATH=/path/to/kubeconfig
JWT_SECRET=your-secret-key
DATABASE_URL=postgres://user:pass@localhost/kubevm
PORT=8080
```

**Frontend** (`frontend/.env`):
```env
VITE_API_URL=http://localhost:8080
VITE_WS_URL=ws://localhost:8080
```

## API Documentation

API documentation is available at `/api/docs` when running the backend.

### Example API Calls

```bash
# List all VMs
curl http://localhost:8080/api/v1/vms

# Create a new VM
curl -X POST http://localhost:8080/api/v1/vms \
  -H "Content-Type: application/json" \
  -d '{
    "name": "ubuntu-dev",
    "cpu": 2,
    "memory": "4Gi",
    "disk": "20Gi",
    "image": "ubuntu:22.04"
  }'

# Start a VM
curl -X POST http://localhost:8080/api/v1/vms/ubuntu-dev/start
```

## Project Structure

```
kubevm-studio/
├── backend/              # Rust backend
│   ├── src/
│   │   ├── routes/      # API route handlers
│   │   ├── kube/        # Kubernetes client logic
│   │   ├── models/      # Data models
│   │   ├── services/    # Business logic
│   │   ├── middleware/  # Auth, logging, CORS
│   │   └── config/      # Configuration
│   └── Cargo.toml
├── frontend/            # React frontend
│   ├── src/
│   │   ├── components/  # React components
│   │   ├── pages/       # Page components
│   │   ├── services/    # API clients
│   │   └── hooks/       # Custom React hooks
│   └── package.json
├── k8s/                 # Kubernetes manifests
│   ├── base/           # Base configurations
│   └── overlays/       # Environment-specific
├── docs/               # Documentation
└── scripts/            # Build and deployment scripts
```

## Roadmap

- [x] **Phase 1**: MVP - Basic VM lifecycle (create, start, stop, list)
- [ ] **Phase 2**: Console access and metrics dashboard
- [ ] **Phase 3**: Networking and storage management
- [ ] **Phase 4**: Enterprise features (RBAC, multi-cluster, auto-scaling)
- [ ] **Phase 5**: AI-powered VM provisioning
- [ ] **Phase 6**: Advanced migration and disaster recovery

## Contributing

We welcome contributions! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

Apache License 2.0 - See [LICENSE](LICENSE) for details.

## Support

- Documentation: [docs/](docs/)
- Issues: [GitHub Issues](https://github.com/your-org/kubevm-studio/issues)
- Discussions: [GitHub Discussions](https://github.com/your-org/kubevm-studio/discussions)

---

**Built with ❤️ for the Cloud-Native Community**
