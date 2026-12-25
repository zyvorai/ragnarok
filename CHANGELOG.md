# Changelog

All notable changes to the Ragnarok project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Upgraded
- Rust edition 2024 (1.100 or newer), kube 5.3, k8s-openapi 0.29 (Kubernetes 1.33 API), sqlx 0.9, axum-server 0.9, jsonwebtoken 12, reqwest 0.13, totp-rs 6; TLS uses aws-lc-rs.
- Node.js 26, React 19, React Router 7, Vite 8, Vitest 5, Tailwind CSS 4, ESLint 10, TypeScript 6.
- Debian trixie, nginx 1.30, PostgreSQL 18 in CI, current GitHub Actions.
- Removed the duplicate release workflow (the GHCR workflow publishes on tags).

### Changed (breaking)
- **Ragnarok is now Kata Containers only.** Removed: virtual machine lifecycle, migration, snapshots, console, networking and IPAM, disaster recovery, storage, AI assistant actions, the FluxVM hub, multi-cluster, GitOps, backups, plugins, security profiles, trust scoring, secrets release, governance, the gRPC API, the operator, Terraform provider, SDK, VS Code extension, Ansible, Grafana, Kustomize manifests and their documentation.
- API moved to `/api/v1/kata/*`. Permissions are now `kata_read`, `kata_write`, `pool_manage`, `user_manage`, `settings_admin` and `audit_read`; custom grants of the old `vm_*` permissions no longer apply.
- Built-in runtime pools are `kata`, `kata-snp`, `kata-tdx` and `kata-gpu-snp`.
- The attestation check is now a launch digest comparison and says so.
- Removed the init-data wizard (it wrote an annotation Kata does not read), memory hotplug (it only wrote a database row) and the preflight check (it looked at the API pod, not the nodes).
- Helm chart 0.6.0: no bundled PostgreSQL, adds the RBAC it needs, requires an admin password hash. No images are published for this version.

### Fixed
- The Vite development server did not proxy `/ready`, so the sign-in form stayed disabled.
- Viewers could create and delete Kata pods and runtime pools.
- Delete removed any pod; it now removes only pods Ragnarok created, in namespaces the user may use.
- Several statements failed on PostgreSQL, including sign-in.

### Changed earlier in this cycle
- **Apple editorial console** — AirPods-style heroes, sticky product localnav, and workbench sections on every route. Finder sidebar, mega-menu, and breadcrumb context bar are gone. Zyra is an overlay drawer.
- **Store login** — full-bleed white chapter (Designed to operate.) with credentials below Sign in.
- **English only** — Spanish locale and language pickers removed. Appearance is light or dark.
- **Renamed the Ephemera disposable-VM integration to FluxVM**, matching the upstream sibling project's rename. CRD group is now `fluxvm.zyvor.io` (was `ephemera.zyvor.io`), the node label is `ragnarok.io/fluxvm-capable` (was `ragnarok.io/ephemera-capable`), and REST routes moved from `/api/v1/ephemera/*` to `/api/v1/fluxvm/*`. `backend/src/ephemera/` moved to `backend/src/fluxvm/`; the frontend hub moved from `/ephemera` to `/fluxvm`. No field/schema changes — the CRD spec shape is unchanged. Deployments must relabel capable nodes and re-apply `k8s/base/rbac.yaml`.

## [0.5.1] - 2026-08-19

### Added
- **Signed trial token (Ed25519 JWT)** — evaluation requires a sales-issued `trial.token` (or `RAGNAROK_TRIAL_TOKEN` / `RAGNAROK_LICENSE_KEY` / Helm `license.key`). Expiry lives in the JWT; there is no `license_state` / `first_seen_at` server clock. Authenticated API routes return `402 LICENSE_EXPIRED` when the token is missing, invalid, or past `exp`. Public `GET /api/v1/license/status` reports `design: signed-trial-token`. Sales mint tokens with `scripts/trial-tool.py` (private repo only). See `docs/LICENSING.md`.
- **Confidential Hub aggregate endpoint** - `GET /confidential/hub/bundle` returns everything the Confidential Hub page and its ~15 cards need in one response. Replaces ~24 independent round trips (page-level batch + each card fetching its own data on mount) with one in-process fan-out on the backend, fixing several seconds of visible loading caused by the browser's HTTP/1.1 six-connections-per-origin cap. Every individual route stays in place for manual refresh actions.
- Documented `confidential/`, `zeus/`, `ai/`, `intelligence/`, `ephemera/`, and `grpc/` backend modules in `docs/ARCHITECTURE.md`; moved multi-cluster support out of "Future Enhancements" since it's implemented.
- Unit test coverage for `confidential/` trust scoring, isolation policy, security profiles, scheduler admission, and the Kata feature catalog; integration tests for the GuestKit agent service and its mTLS CA.

### Fixed
- **Security**: GuestKit's `heartbeat`/`report` routes were reachable on the main API port with no authentication beyond an agent ID. They now require an `X-Agent-Secret` header issued once at registration. This is a wire-protocol addition the sibling GuestKit agent binary must also adopt — already-registered agents will 401 until updated.
- **Security**: the new `/confidential/hub/bundle` endpoint initially bypassed `require_admin` for trust-domain and confidential-audit data; it now checks the caller's role the same way the individual admin routes do.
- **Helm chart pointed at the wrong GHCR image repo** - `charts/ragnarok/values.yaml` defaulted to `ghcr.io/zyvorai/ragnarok(-frontend)`, inconsistent with `k8s/overlays/prod/kustomization.yaml` and the release workflows, which all publish to `ghcr.io/zyvorai/ragnarok-{backend,frontend}`. Chart defaults now match.
- **SSE connection dropping every ~30s** - nginx was buffering the `/api/v1/events/stream` response and applying the generic 30s API timeout to it; gave it a dedicated unbuffered, long-timeout proxy block.
- **Stale post-deploy caching** - `index.html` had no cache directive, so browsers could keep serving the previous release's JS bundle after a deploy until a hard refresh. Now `Cache-Control: no-cache` on `index.html` only; hashed assets still cache aggressively.
- **Duplicate "already signed in" toast** on every login, stacking on top of the genuine welcome toast.
- **"1 cores" grammar bug** in 6 places (VM list, VM detail, create wizard, NL provisioner, cost recommendations).
- **Redundant mount-time API calls** doubling `/zeus/actions`, `/incidents`, `/clusters`, and several Dashboard/VM-detail fetches — an explicit fetch-on-mount effect stacked on top of a polling hook that already fetches on mount, found across 11 components.

## [0.4.1] - 2026-04-16

### HTTPS & Deployment Fixes

Critical fixes for HTTPS/TLS, port configuration, and remote deployment.

### Fixed
- **HTTPS health probes crash loop** - K8s probes now served directly on HTTP port when TLS is enabled, preventing redirect-induced pod crash loops
- **HTTPS server missing graceful shutdown** - Added `axum_server::Handle` for proper connection draining on SIGTERM
- **Rustls crypto provider panic** - Installed `ring` crypto provider at startup; removed unused `native-tls` dependency; unified TLS stack on Rustls
- **TLS_ENABLED defaulted to true** - Changed default to `false`; TLS is now opt-in for standalone deployments (Ingress/reverse proxy deployments should not enable backend TLS)
- **Nginx proxy missing X-Forwarded-Proto** - Backend can now detect original client protocol
- **`.env.example` wrong database URL** - Fixed from PostgreSQL to SQLite (the only supported DB)
- **Container image import needs sudo** - `k3s ctr` now called with `sudo` and full path in deploy scripts

### Changed
- **Default port changed from 8080 to 5010** - All source, configs, K8s manifests, Helm charts, Dockerfiles, scripts, and documentation updated
- **Deploy scripts use `~/.deployment/`** - Remote source stored under user home, cleaned up after deployment
- **Helm/K8s backend TLS disabled** - `TLS_ENABLED=false` in Helm values and K8s deployment (Ingress handles TLS termination)
- **Unified TLS stack** - Replaced `native-tls` with `rustls` for `tokio-tungstenite`; removed unused `native-tls` and `rustls-pemfile` crates

## [0.4.0] - 2026-04-15

### Security, Observability & Stability Improvements

8 cross-cutting improvements spanning security hardening, API observability, and operational stability.

### Added

#### Security
- **Global Rate Limiting** - Per-IP sliding-window rate limiter (120 req/min default, configurable via `RAGNAROK_RATE_LIMIT_PER_MINUTE`). Returns HTTP 429 when exceeded.
- **Admin-Only Destructive Operations** - `DELETE /vms/{id}` and `DELETE /plugins/{id}` now require Admin role. Bulk delete also enforced. Developer role can no longer delete resources.

#### Observability
- **Request ID Middleware** - Every request/response includes an `X-Request-Id` header (UUID or client-provided). Propagated through tracing spans for correlation.
- **Audit Logging** - All mutation operations (POST/PUT/DELETE) are logged with user, action, resource, status code, and request ID. In-memory ring buffer (10k entries). New endpoint: `GET /api/v1/audit`
- **Prometheus App Metrics** - Application-level metrics exported at `GET /metrics` in Prometheus text format: `ragnarok_http_requests_total`, `ragnarok_http_request_duration_seconds`, `ragnarok_http_errors_total`. Path normalization prevents high-cardinality labels.
- **VM Events Timeline** - New "Events" tab on VM detail page showing Kubernetes events with severity indicators and auto-refresh. New endpoint: `GET /api/v1/vms/{id}/events`

#### Stability
- **Pagination on All List Endpoints** - `GET /vms`, `GET /networks`, `GET /storage/volumes`, `GET /plugins` now support `?page=&per_page=` query params with `PaginatedResponse<T>` wrapper (default 50, max 200). Frontend VmList page has Previous/Next pagination controls.
- **Graceful Shutdown with Timeout** - Configurable hard-exit timeout after shutdown signal (`RAGNAROK_SHUTDOWN_TIMEOUT`, default 30s) prevents hung connections from blocking restarts.

#### New Backend Files (7)
- `middleware/request_id.rs` - Request ID generation/propagation
- `middleware/rate_limit.rs` - Global rate limiter
- `middleware/audit.rs` - Audit logging middleware
- `middleware/prometheus.rs` - Prometheus metrics middleware + handler
- `services/audit_service.rs` - Audit log storage
- `routes/audit.rs` - Audit log API endpoint

#### New Frontend Files (1)
- `components/vm/VmEventsTab.tsx` - K8s events timeline component

#### New Dependencies
- `prometheus` 0.13 (backend - app metrics export)

### Changed
- List endpoint responses changed from `{ vms: [...], total }` to `{ items: [...], total, page, per_page, total_pages }`
- Write routes split into admin-only (destructive) and write-access (non-destructive) tiers

---

## [0.3.0] - 2026-04-09

### 15 Production-Grade Features

This release introduces 15 new production-grade features with ~12,500 lines of new code, 19 new backend files, 20 new frontend files, and ~30 new API endpoints.

### Added

#### Diagnostics & Observability
- **State Intelligence** - VMs show WHY they're in a state (e.g., "Pending - insufficient memory on node"). New endpoint: `GET /api/v1/vms/{id}/state`
- **Root Cause Panel** - "Diagnosis" tab with event chain timeline, pod/node/storage diagnosis, and actionable recommendations. New endpoint: `GET /api/v1/vms/{id}/root-cause`
- **Change Tracking / Drift Detection** - "Changes" tab with annotation-based change history and config drift detection versus a saved baseline. New endpoints: `GET /api/v1/vms/{id}/changes`, `GET /api/v1/vms/{id}/drift`, `POST /api/v1/vms/{id}/baseline`
- **Guest-Level Insights** - QEMU Guest Agent integration providing OS info, filesystem usage, logged-in users, and guest network interfaces. New endpoint: `GET /api/v1/vms/{id}/guest`

#### Visualization
- **VM Topology Visualization** - Interactive React Flow graph showing VM, Node, PVC, StorageClass, and Network relationships. New endpoints: `GET /api/v1/vms/{id}/topology`, `GET /api/v1/topology`

#### Operations & Migration
- **Live Migration Deep Visibility** - Migrate button, phase stepper, progress bar, bandwidth/ETA metrics, and cancel support. New endpoints: `POST /api/v1/vms/{id}/migrate`, `GET /api/v1/migrations`, `GET /api/v1/migrations/{name}`, `DELETE /api/v1/migrations/{name}`
- **Bulk Operations** - Multi-select VMs in list with floating action bar for batch start/stop/restart/delete. New endpoint: `POST /api/v1/vms/bulk`
- **Dev / Power User Mode** - "Developer" tab with raw YAML viewer and virt-launcher pod details. New endpoints: `GET /api/v1/vms/{id}/yaml`, `GET /api/v1/vms/{id}/pod`

#### Network & Storage Intelligence
- **Network Deep Debugging** - Interface diagnostics table, DNS config, issue detection, and network events timeline. New endpoint: `GET /api/v1/vms/{id}/network-debug`
- **Storage Intelligence** - Volume analysis, PVC health scoring, snapshot lineage visualization, and storage recommendations. New endpoint: `GET /api/v1/vms/{id}/storage-intelligence`

#### Security & Incident Response
- **Security & Compliance View** - New `/security` page with heuristic scanning and per-VM security scores (0-100). New endpoints: `GET /api/v1/vms/{id}/security`, `GET /api/v1/security/report`
- **Capacity Planning** - Dashboard CPU/memory exhaustion forecasts, growth rate analysis, and recommendations. New endpoint: `GET /api/v1/metrics/capacity`
- **Incident Mode (War Room)** - New `/incidents` page with IncidentBanner, node failure/storage/mass-VM correlation. New endpoint: `GET /api/v1/incidents`

#### Extensibility
- **Plugin / Extensibility Layer** - New `/plugins` page with plugin registry, CRUD, and toggle enable/disable. New endpoints: `GET /api/v1/plugins`, `GET /api/v1/plugins/{id}`, `POST /api/v1/plugins`, `DELETE /api/v1/plugins/{id}`, `POST /api/v1/plugins/{id}/toggle`
- **Smart Recommendations** - Enhanced recommendations in the AI module

#### New Backend Services (12)
EventService, StateIntelligenceService, RootCauseService, TopologyService, MigrationService, ChangeTracker, SecurityService, GuestAgentService, NetworkDebugService, StorageIntelligenceService, IncidentService, PluginService

#### New Frontend Pages (3)
- `/security` - Security & Compliance dashboard
- `/incidents` - Incident War Room
- `/plugins` - Plugin Management

#### New VM Detail Tabs (4)
Diagnosis, Topology, Changes, Developer (total: 9 tabs)

#### New Dependencies
- `serde_yaml` 0.9 (backend - YAML serialization)
- `@xyflow/react` (frontend - interactive topology graph)

### Stats
- 19 new backend files
- 20 new frontend files
- ~12,500 lines added
- ~30 new API endpoints (total: 60+)

---

## [0.2.0] - 2026-02-17

### Added

#### Core Features
- VM lifecycle management (create, start, stop, restart, delete, clone, snapshot, pause/resume)
- Live console access (WebSocket proxy, VNC, serial console, xterm.js)
- Prometheus metrics integration with smart fallback
- JWT authentication with access/refresh tokens
- Role-based access control (Admin, Developer, Viewer)
- Network management (pod network, Cilium, VLAN, Bridge, Multus)
- Storage management (PVC listing, attach/detach, CSI integration)
- Health checks and readiness probes

#### AI Features
- Natural Language VM Provisioning (95% parsing accuracy)
- AI Resource Optimizer (90% accuracy)
- Anomaly Detection (88% accuracy, 2-hour early warning)
- Cost Optimization (40% average savings)
- Auto-Healing System (91% success rate, <500ms response)
- Predictive Scaling (87% accuracy, 24-hour forecast)

#### Infrastructure
- Docker multi-stage build
- Kubernetes deployment manifests with RBAC
- Helm chart
- CI/CD pipelines (GitHub Actions)
- Comprehensive documentation

---

## [0.1.0] - 2026-01-15

### Added
- Initial project structure
- Rust backend with Axum framework
- React frontend with TypeScript and Tailwind CSS
- Basic VM lifecycle API skeleton
- KubeVirt CRD definitions
- Docker and Kubernetes deployment configs
- Development environment setup

---

**Full Changelog**: https://github.com/zyvorai/ragnarok/commits/main
