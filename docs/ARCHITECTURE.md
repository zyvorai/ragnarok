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
          │  - VirtualMachineInstanceMigrations         │
          │  - DataVolumes                             │
          │  - NetworkAttachmentDefinitions            │
          │  - Events, Pods, Nodes, StorageClasses     │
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
1. **API Gateway**: REST API for all VM operations (60+ endpoints)
2. **Kubernetes Client**: Interact with KubeVirt CRDs including VmiMigration
3. **WebSocket Proxy**: Tunnel VM console connections
4. **Authentication**: JWT-based auth
5. **Metrics Aggregation**: Query Prometheus + capacity planning
6. **Business Logic**: VM lifecycle management
7. **State Intelligence**: VM state reasoning and root cause analysis
8. **Migration Management**: Live migration with phase tracking
9. **Security Scanning**: Heuristic security checks and compliance
10. **Plugin System**: Extensible plugin registry
11. **Incident Detection**: Node/storage failure correlation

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
│   └── virt.rs          # KubeVirt CRDs (incl. VmiMigration)
├── models/        # Data models
├── services/      # Business logic (19 services)
│   ├── vm_service.rs
│   ├── network_service.rs
│   ├── storage_service.rs
│   ├── metrics_service.rs
│   ├── auth_service.rs
│   ├── console_service.rs
│   ├── event_service.rs
│   ├── state_intelligence.rs
│   ├── root_cause.rs
│   ├── topology_service.rs
│   ├── migration_service.rs
│   ├── change_tracker.rs
│   ├── security_service.rs
│   ├── guest_agent_service.rs
│   ├── network_debug.rs
│   ├── storage_intelligence.rs
│   ├── incident_service.rs
│   └── plugin_service.rs
├── middleware/    # Auth, logging, etc.
└── config/        # Configuration
```

### 3. Kubernetes Layer

**Components:**
- **KubeVirt**: VM orchestration
- **KubeVirt Migrations**: VirtualMachineInstanceMigration CRD
- **Cilium**: Advanced networking (optional)
- **CSI Driver**: Persistent storage
- **Prometheus**: Metrics collection
- **Multus**: Multi-network support (optional)
- **K8s Events**: Event queries for state intelligence
- **QEMU Guest Agent**: Guest OS information (optional)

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

### 4. State Intelligence Flow

```
K8s Events API + Pod API + Node API
    │
    │ Query events, conditions
    ▼
EventService
    │
    │ Correlate events
    ▼
StateIntelligenceService
    │
    │ Reason about state
    ▼
Backend /vms/{id}/state endpoint
    │
    │ REST API
    ▼
Frontend State Panel
```

### 5. Root Cause Analysis Flow

```
VM is in error state
    │
    │ Query events, pod, node, storage
    ▼
RootCauseService
    │
    │ Build event chain
    │ Diagnose pod/node/storage
    ▼
Root cause + recommendations
    │
    │ REST API
    ▼
Frontend Root Cause Panel
```

### 6. Live Migration Flow

```
User triggers migration
    │
    │ POST /vms/{id}/migrate
    ▼
MigrationService
    │
    │ Create VirtualMachineInstanceMigration CR
    ▼
KubeVirt Migration Controller
    │
    │ Phase transitions (Pending → Scheduling → Scheduled → Running → Succeeded)
    ▼
Backend polls migration status
    │
    │ GET /migrations/{name}
    ▼
Frontend Migration Tracker
```

### 7. Topology Flow

```
TopologyService
    │
    │ Query VMs, Pods, Nodes, PVCs
    ▼
Build relationship graph
    │
    │ Nodes: VMs, Pods, Nodes, Volumes
    │ Edges: runs_as, scheduled_on, uses
    ▼
Backend /topology endpoint
    │
    │ REST API
    ▼
Frontend Interactive Graph
```

### 8. Incident Detection Flow

```
IncidentService
    │
    │ Monitor node conditions, storage, VM failures
    ▼
Correlate failures
    │
    │ Detect: node failure, storage issues, mass failures
    ▼
Active incidents list
    │
    │ GET /incidents
    ▼
Frontend Incident Panel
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

## Recently Added Architecture Components (v0.3.0)

1. **State Intelligence Layer**
   - EventService queries K8s Events API
   - StateIntelligenceService correlates events with pod/node conditions
   - RootCauseService builds event chains and diagnoses failures

2. **Migration Layer**
   - MigrationService manages VirtualMachineInstanceMigration CRDs
   - Phase tracking with Prometheus metrics integration
   - Migration cancellation support

3. **Security Layer**
   - SecurityService performs heuristic security scanning
   - Per-VM scoring and cluster-wide security reports
   - Compliance checking against best practices

4. **Plugin Architecture**
   - PluginService provides an in-memory plugin registry
   - Built-in providers for extensibility
   - Enable/disable plugin management via API

5. **Observability Enhancements**
   - TopologyService builds VM relationship graphs
   - IncidentService detects and correlates failures
   - ChangeTracker tracks configuration drift
   - StorageIntelligenceService analyzes volume health
   - NetworkDebugService provides interface diagnostics
   - GuestAgentService integrates with QEMU guest agent

## Future Architecture Enhancements

1. **Multi-Cluster Support**
   - Cluster registry
   - Cross-cluster VM migration
   - Federated metrics

2. **GitOps Integration**
   - ArgoCD/Flux for VM definitions
   - Git as source of truth
   - Automated reconciliation

3. **Advanced Networking**
   - Service mesh integration
   - Traffic mirroring
   - Network observability (partially done via NetworkDebugService)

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
