# KubeVM Studio Architecture

## Overview

KubeVM Studio is built as a modern, cloud-native application with a clear separation between frontend, backend, and infrastructure layers.

## System Architecture

```
┌─────────────────────────────────────────────────────────┐
│                      Web Browser                        │
│                   (React + TypeScript)                  │
└────────────────────────┬────────────────────────────────┘
                         │ HTTPS / WebSocket
┌────────────────────────▼────────────────────────────────┐
│                  Ingress Controller                     │
│                     (nginx/traefik)                     │
└────────┬────────────────────────────────┬───────────────┘
         │                                │
┌────────▼──────────┐          ┌─────────▼──────────────┐
│   Frontend Pod    │          │    Backend Pod         │
│   (nginx)         │          │    (Rust + Axum)       │
│   - Static Files  │          │    - API Server        │
│   - SPA Routing   │          │    - WebSocket Proxy   │
└───────────────────┘          │    - K8s Client        │
                               └──────────┬──────────────┘
                                          │
                    ┌─────────────────────┼─────────────────────┐
                    │                     │                     │
          ┌─────────▼──────┐    ┌────────▼────────┐  ┌────────▼────────┐
          │  Kubernetes    │    │   Prometheus    │  │   PostgreSQL    │
          │  API Server    │    │   (Metrics)     │  │   (App Data)    │
          └────────┬───────┘    └─────────────────┘  └─────────────────┘
                   │
          ┌────────▼───────────────────────────────────┐
          │           KubeVirt Resources               │
          │  - VirtualMachines                         │
          │  - VirtualMachineInstances                 │
          │  - DataVolumes                             │
          │  - NetworkAttachmentDefinitions            │
          └────────────────────────────────────────────┘
```

## Components

### 1. Frontend (React)

**Technology Stack:**
- React 18 with TypeScript
- Vite for build tooling
- Tailwind CSS for styling
- React Router for navigation
- Axios for HTTP requests
- xterm.js for console emulation

**Key Features:**
- Dashboard with cluster overview
- VM lifecycle management UI
- Real-time metrics visualization
- Web-based VM console
- Network and storage management

**File Structure:**
```
frontend/src/
├── components/     # Reusable UI components
├── pages/         # Page components
├── services/      # API clients
├── hooks/         # Custom React hooks
├── types/         # TypeScript type definitions
└── utils/         # Utility functions
```

### 2. Backend (Rust + Axum)

**Technology Stack:**
- Rust 1.75+
- Axum web framework
- kube-rs for Kubernetes API
- tokio for async runtime
- SQLx for database access

**Key Responsibilities:**
1. **API Gateway**: REST API for all VM operations
2. **Kubernetes Client**: Interact with KubeVirt CRDs
3. **WebSocket Proxy**: Tunnel VM console connections
4. **Authentication**: JWT-based auth
5. **Metrics Aggregation**: Query Prometheus
6. **Business Logic**: VM lifecycle management

**File Structure:**
```
backend/src/
├── routes/        # API route handlers
│   ├── vms.rs
│   ├── networks.rs
│   ├── storage.rs
│   ├── metrics.rs
│   └── console.rs
├── kube/          # Kubernetes client logic
│   ├── client.rs
│   └── virt.rs
├── models/        # Data models
├── services/      # Business logic
├── middleware/    # Auth, logging, etc.
└── config/        # Configuration
```

### 3. Kubernetes Layer

**Components:**
- **KubeVirt**: VM orchestration
- **Cilium**: Advanced networking (optional)
- **CSI Driver**: Persistent storage
- **Prometheus**: Metrics collection
- **Multus**: Multi-network support (optional)

## Data Flow

### 1. VM Creation Flow

```
User (Browser)
    │
    │ POST /api/v1/vms
    ▼
Backend API
    │
    │ Validate request
    ▼
Build VirtualMachine CRD
    │
    │ kubectl apply
    ▼
Kubernetes API
    │
    ▼
KubeVirt Operator
    │
    │ Create VMI
    ▼
VirtualMachineInstance
    │
    │ Start VM
    ▼
Running VM Pod
```

### 2. Console Access Flow

```
User clicks "Open Console"
    │
    │ WebSocket connection
    ▼
Backend WS Handler
    │
    │ Authenticate
    ▼
Connect to KubeVirt VNC
    │
    │ Proxy data
    ▼
VM Console (VNC/Serial)
    │
    │ Bidirectional stream
    ▼
xterm.js in Browser
```

### 3. Metrics Flow

```
Prometheus
    │ Scrape metrics
    ▼
KubeVirt Metrics
    │
    │ Query PromQL
    ▼
Backend /metrics endpoint
    │
    │ REST API
    ▼
Frontend Charts
```

## Security Architecture

### Authentication
- JWT-based authentication (Bearer token in header, query param fallback for WebSocket)
- Token expiry (configurable, default 1h) and refresh tokens (7 day)
- User credentials loaded from environment variables (no hardcoded defaults)
- Login rate limiting: 10 attempts per 60s per IP (HTTP 429)
- Bcrypt password hashing with constant-time comparison

### Authorization
```
User → JWT Token → Backend Middleware → Namespace Scope Check → K8s RBAC → KubeVirt Resources
```

- **Roles**: Admin (full access), Developer (read + write), Viewer (read only)
- **Namespace scoping**: All operations enforced to configured `DEFAULT_NAMESPACE`
- **K8s RBAC**: Namespace-scoped Role (not ClusterRole) for least privilege

### Network Security
- All external traffic via Ingress with TLS
- **Default-deny NetworkPolicies** for all pods
- Explicit allow rules: frontend←ingress, backend←frontend, backend→k8s-api/prometheus/postgres
- Pod Security Standards: `restricted` enforce/audit/warn on namespace
- Non-root containers with `readOnlyRootFilesystem`, `allowPrivilegeEscalation: false`
- Cilium security policies (optional)

## Scalability

### Backend Scaling
- Stateless design enables horizontal scaling
- Multiple backend replicas behind service
- Session affinity not required (except WebSocket)

### Database
- PostgreSQL for application data
- Connection pooling
- Read replicas for scaling (future)

### Metrics
- Prometheus federation for large clusters
- Metric retention policies
- Query optimization

## High Availability

### Application Layer
- Multiple frontend replicas
- Multiple backend replicas
- Health checks and readiness probes

### Data Layer
- PostgreSQL replication
- PVC backup strategies
- VM snapshot capabilities

## Monitoring & Observability

### Metrics
- Prometheus for infrastructure metrics
- Custom metrics for VM lifecycle events
- Grafana dashboards

### Logging
- Structured logging (JSON)
- Log aggregation (ELK/Loki)
- Trace IDs for request tracking

### Tracing
- Distributed tracing support
- Integration with OpenTelemetry (future)

## Future Architecture Enhancements

1. **Multi-Cluster Support**
   - Cluster registry
   - Cross-cluster VM migration
   - Federated metrics

2. **GitOps Integration**
   - ArgoCD/Flux for VM definitions
   - Git as source of truth
   - Automated reconciliation

3. **AI/ML Features**
   - Resource recommendation engine
   - Anomaly detection
   - Predictive scaling

4. **Advanced Networking**
   - Service mesh integration
   - Traffic mirroring
   - Network observability

## Performance Considerations

### Backend
- Async I/O with tokio
- Connection pooling
- Response caching
- Request batching

### Frontend
- Code splitting
- Lazy loading
- Asset optimization
- CDN delivery

### Database
- Query optimization
- Proper indexing
- Connection pooling
- Read replicas

## Deployment Topology

### Development
```
docker-compose → All-in-one local environment
```

### Staging/Production
```
Kubernetes Cluster
├── Namespace: kubevm-studio
│   ├── Frontend Deployment (2+ replicas)
│   ├── Backend Deployment (2+ replicas)
│   └── PostgreSQL StatefulSet
└── Namespace: kubevirt
    └── KubeVirt Components
```
