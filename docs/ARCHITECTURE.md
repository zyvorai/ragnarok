# Ragnarok Architecture

## Overview

Ragnarok is built as a modern, cloud-native application with a clear separation between frontend, backend, and infrastructure layers.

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
4. **Authentication & Authorization**: JWT-based auth with Admin/Developer/Viewer roles
5. **Rate Limiting**: Per-IP sliding-window rate limiter
6. **Audit Logging**: All mutations logged with user, action, resource, status
7. **Metrics Aggregation**: Query Prometheus + capacity planning
8. **App Metrics Export**: Prometheus-format request count/duration/error metrics at `/metrics`
9. **Business Logic**: VM lifecycle management
10. **State Intelligence**: VM state reasoning and root cause analysis
11. **Migration Management**: Live migration with phase tracking
12. **Security Scanning**: Heuristic security checks and compliance
13. **Plugin System**: Extensible plugin registry
14. **Incident Detection**: Node/storage failure correlation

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
├── middleware/     # Request pipeline
│   ├── auth.rs          # JWT auth + role guards (require_auth, require_write_access, require_admin)
│   ├── request_id.rs    # X-Request-Id generation/propagation
│   ├── rate_limit.rs    # Per-IP sliding-window rate limiter
│   ├── audit.rs         # Mutation audit logging
│   └── prometheus.rs    # Request count/duration/error metrics
├── services/
│   ├── audit_service.rs # In-memory audit log (ring buffer)
│   └── ...              # 34 services total
└── config/        # Configuration
```

> The list above covers the core VM/network/storage/auth surface. The subsystems below
> have grown large enough to warrant their own sections.

### Confidential Computing (`confidential/`)

~36 files covering TEE attestation (SEV-SNP/TDX), trust scoring and enforcement, Kata
Containers catalog/hotplug/init-data, SPIRE/KBS/Vault secret brokering, sovereign mode
(BYOK, offline attestation, region lock), and pre-migration attestation gating. Exposes
its own HTTP API surface (`routes/confidential.rs`) that an external Aether control
plane can also call. See [docs/CONFIDENTIAL.md](CONFIDENTIAL.md) for the full story.

### Zeus AI Copilot (`zeus/`)

The conversational AI orchestrator behind the in-app copilot. `router.rs` picks a
specialist agent per query, `providers/` holds pluggable LLM backends (Anthropic,
OpenAI, Ollama — falls back to built-in heuristics with no key configured), `memory.rs`
persists chat sessions to the database, and `orchestrator.rs` ties context resolution,
agent routing, and provider calls together, calling into `intelligence::copilot` for
evidence-backed recommendations.

### AI Heuristics (`ai/`)

Rule-based, deterministic VM management helpers — **not ML models**: auto-healer
(detects crashed/OOM/high-CPU VMs, applies restart/scale actions with a confidence
score), anomaly detector, cost optimizer, NL provisioner (parses plain-English prompts
into `CreateVmRequest`), and predictive scaler.

### Intelligence Engine (`intelligence/`)

Deeper cross-signal analysis, distinct from `ai/`'s per-VM heuristics and `zeus/`'s chat
layer: collectors and engines for capacity planning, digital twin modeling, drift
remediation, forecasting, hypothesis generation, incident graphs, and placement, plus a
background baseline worker and an explainability layer.

### Ephemera (`ephemera/`)

Disposable QEMU/Cloud Hypervisor/Firecracker VMs, provisioned by a separate sibling
`ephemera-kube` operator (not part of this repo). This module only creates/reads/deletes
`DisposableVm` custom resources and reports `status.phase` — it degrades gracefully to
an "operator not detected" banner when the sibling operator isn't installed.

### Multi-Cluster Support (`services/cluster_manager.rs`)

`ClusterManager` resolves and TTL-caches a `kube::Client` per registered cluster; the
`X-Cluster-Id` header is resolved per-request by `middleware/cluster.rs` and threaded
through nearly every cluster-aware service (VM, network, storage, console, migration,
topology, etc.). Full CRUD for the cluster registry is exposed at `routes/clusters.rs`
(list, register, health-check, delete).

### gRPC API (`grpc/`)

A `tonic`-based `PlatformService` (health, phase_catalog, list_vms) runs alongside the
Axum HTTP server for programmatic/external clients, with optional bearer-token auth via
`RAGNAROK_GRPC_AUTH_TOKEN`.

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
User → JWT Token → Rate Limiter → Auth Middleware → Role Guard → Namespace Scope Check → K8s RBAC → KubeVirt Resources
```

- **Roles**: Admin (full access), Developer (read + write, no delete), Viewer (read only)
- **Admin-only operations**: DELETE VM, DELETE plugin, bulk delete
- **Namespace scoping**: All operations enforced to configured `DEFAULT_NAMESPACE`
- **K8s RBAC**: Namespace-scoped Role (not ClusterRole) for least privilege

### Rate Limiting
- **Global rate limit**: 120 requests/min per IP across all API endpoints (configurable via `RAGNAROK_RATE_LIMIT_PER_MINUTE`)
- **Login rate limit**: Additional 10 attempts/60s per IP
- Sliding-window algorithm with periodic cleanup at 25k tracked IPs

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
- **App-level metrics** exported at `GET /metrics` in Prometheus text format:
  - `ragnarok_http_requests_total{method, path, status}` - Request count
  - `ragnarok_http_request_duration_seconds{method, path}` - Latency histogram
  - `ragnarok_http_errors_total{method, path, status}` - Error count
- Path normalization (`:id` placeholders) prevents high-cardinality labels
- Grafana dashboards

### Logging
- Structured logging (JSON)
- **Audit log** for all mutations (user, action, resource, status, request ID)
- Log aggregation (ELK/Loki)

### Request Tracing
- `X-Request-Id` header on every request/response (UUID or client-provided)
- Request IDs propagated through tracing spans
- Integration with OpenTelemetry (future)

## Recently Added Architecture Components (v0.4.0)

1. **Middleware Pipeline** (v0.4.0)
   - Request ID generation/propagation (`X-Request-Id`)
   - Global per-IP rate limiting (sliding window)
   - Audit logging for all mutations
   - Prometheus metrics collection (request count, duration, errors)
   - Admin-only route guards for destructive operations

2. **Pagination** (v0.4.0)
   - All list endpoints support `?page=&per_page=` with `PaginatedResponse<T>`
   - Default 50 items per page, max 200

3. **Graceful Shutdown** (v0.4.0)
   - Configurable hard-exit timeout after shutdown signal

## Architecture Components (v0.3.0)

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

Cluster registry and per-request cluster resolution are implemented — see
[Multi-Cluster Support](#multi-cluster-support-servicescluster_managerrs) above. Still
outstanding:

1. **Cross-Cluster VM Migration**
   - Migrate a VM's definition and disks between registered clusters

2. **Federated Metrics**
   - Aggregate Prometheus queries across the cluster registry

3. **GitOps Integration**
   - ArgoCD/Flux for VM definitions
   - Git as source of truth
   - Automated reconciliation

4. **Advanced Networking**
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
├── Namespace: ragnarok
│   ├── Frontend Deployment (2+ replicas)
│   ├── Backend Deployment (2+ replicas)
│   └── PostgreSQL StatefulSet
└── Namespace: kubevirt
    └── KubeVirt Components
```
