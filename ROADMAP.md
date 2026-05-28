# Ragnarok Roadmap

## Current packaging version: **0.4.0** (`backend/Cargo.toml`, Helm `appVersion`)

Roadmap headings (v0.3 / v0.4) describe **feature milestones** on `main` and may lead the SemVer on the chart/crate until the next release is cut.

**Recent on `main` (confidential platform):** RuntimePool CRD, security profiles, fabric readiness hub, scheduler admission API, trust domains + confidential audit, extended quotas, trust risk UX. See [docs/SECURITY-PROFILES.md](docs/SECURITY-PROFILES.md) and [docs/RAGNAROK-AETHER-FABRIC.md](docs/RAGNAROK-AETHER-FABRIC.md).

### Confidential infrastructure platform (Phase 1–3 on `main`)

- [x] `RuntimePool` CRD + default pools (`deploy/confidential/runtime-pools/`)
- [x] Security profiles (`sovereign-high`, `standard-confidential`, `sandbox`) on VM create
- [x] Runtime pool inventory API + `/confidential` hub cards
- [x] Fabric readiness panel (CoCo, SPIRE, Aether, pools)
- [x] Scheduler admission helper + optional validating webhook manifest
- [x] Trust risk levels on fleet trust scores
- [x] Trust domains + confidential audit log (`/governance/*`)
- [x] Confidential quota columns (`max_snp_vms`, `max_confidential_vcpu`, `max_gpu_confidential_pods`)
- [x] Phase 4: AI GPU confidential pools (Kata workload API + Hub UI, quota usage, pool CRUD, operator pool sync)
- [x] Phase 5: Full sovereign air-gap federation (region lock, audit export, SPIRE federation status/docs)
- [x] Phase 6: Production governance & fleet automation (trust-domain enforcement, audit on pool/Kata ops, GPU quota UX, operator label cleanup)
- [x] Phase 7: Capacity marketplace — pool ranking + Intelligence UI
- [x] Phase 8: Self-tuning infrastructure — advisory signals + Intelligence UI
- [x] Phase 9: Built-in monitoring dashboards — catalog API + Grafana embed
- [x] Phase 10: Operator production hardening — RagnarokInstance status conditions (BackendReady, FrontendReady, Reconciled)
- [x] Phase 11: Platform health summary — `GET /confidential/platform/summary` + Hub card
- [x] Phase 12: Security hardening — trust policy dry-run validate API + Hub UI; runtime pool list cache
- [x] Phase 13: v1.0 bridge — Ansible collection + confidential fabric playbooks
- [x] Phase 14: Performance — fabric probe + TEE inventory caches (`RAGNAROK_*_CACHE_TTL_SECS`)
- [x] Phase 15: Production docs — migration guide, security hardening, expanded PRODUCTION.md
- [x] Phases 16–740: Ecosystem catalog — see [docs/ROADMAP-PHASES-16-740.md](docs/ROADMAP-PHASES-16-740.md)
- [x] Kata Containers integration K1 — catalog, inventory, preflight, workload lifecycle (see [docs/KATA-INTEGRATION-PLAN.md](docs/KATA-INTEGRATION-PLAN.md))

### v0.5.0 - Intelligence Engine (in progress on `main`)

- [x] Dedicated `backend/src/intelligence/` module with collectors, engines, copilot
- [x] Ops Copilot (`POST /api/v1/intelligence/copilot/ask`) — deterministic-first, optional LLM narrative
- [x] Incident correlation graph + cluster forecast + migration risk intelligence
- [x] Explainable recommendations schema across AI/intelligence outputs
- [x] Placement scoring, drift remediation plans, digital twin simulation, federation summary
- [x] Per-VM behavioral baselines (hourly worker) + `/intelligence` UI hub
- See [docs/INTELLIGENCE.md](docs/INTELLIGENCE.md)

- ✅ Project structure and architecture
- ✅ Rust backend with Axum
- ✅ React frontend with Tailwind
- ✅ Full VM lifecycle management
- ✅ KubeVirt CRD definitions
- ✅ Docker and K8s deployment configs
- ✅ CI/CD pipelines
- ✅ Documentation
- ✅ AI features (6 intelligent agents)
- ✅ 15 production-grade features (v0.3.0)

---

## Phase 1: MVP - Core Features (v0.1.0 - v0.3.0)
**Timeline: Weeks 1-6**

### v0.1.0 - Foundation ✅
- [x] Project setup
- [x] Basic architecture
- [x] Development environment

### v0.2.0 - Basic VM Management ✅
**Completed**

- [x] Implement KubeVirt VM creation
- [x] VM start/stop/restart functionality
- [x] VM list with real data
- [x] VM detail page
- [x] Basic error handling
- [x] Health checks and monitoring
- [x] Console access (WebSocket proxy, VNC, serial, xterm.js)
- [x] Console authentication and session management
- [x] AI features (NLP provisioning, resource optimizer, anomaly detection, cost optimizer, auto-healer, predictive scaler)
- [x] JWT authentication and RBAC
- [x] Network management
- [x] Storage management
- [x] Metrics and Prometheus integration

**Deliverables:**
- Users can create, start, stop, and list VMs
- Working connection to Kubernetes cluster
- Full UI for VM management with console access
- AI-powered natural language VM provisioning

### v0.3.0 - Production-Grade Intelligence ✅
**Completed**

- [x] State intelligence - VMs explain their own state
- [x] Root cause analysis - Diagnosis tab with event chain timeline
- [x] Change tracking / drift detection - Changes tab with config drift vs baseline
- [x] VM topology visualization - Interactive React Flow graph
- [x] Live migration deep visibility - Phase stepper, progress bar, cancel support
- [x] Guest-level insights - QEMU Guest Agent integration
- [x] Network deep debugging - Interface diagnostics, DNS config, issue detection
- [x] Storage intelligence - PVC health scoring, snapshot lineage, recommendations
- [x] Security & compliance view - /security page with per-VM scores 0-100
- [x] Capacity planning - CPU/memory exhaustion forecasts on dashboard
- [x] Dev / power user mode - Developer tab with raw YAML and pod details
- [x] Bulk operations - Multi-select with floating action bar
- [x] Incident mode (war room) - /incidents page with correlation engine
- [x] Plugin / extensibility layer - /plugins page with registry and CRUD
- [x] Smart recommendations - Enhanced AI recommendations

**New Backend Services (12):**
EventService, StateIntelligenceService, RootCauseService, TopologyService, MigrationService, ChangeTracker, SecurityService, GuestAgentService, NetworkDebugService, StorageIntelligenceService, IncidentService, PluginService

**New API Endpoints (~30):**
State analysis, root cause, change history, drift detection, topology, migration, security scanning, YAML/pod inspection, guest agent, network debugging, storage intelligence, capacity forecast, incidents, bulk operations, plugin management

**New Frontend Pages (3):**
/security, /incidents, /plugins

**New VM Detail Tabs (4):**
Diagnosis, Topology, Changes, Developer

**New Dependencies:**
- serde_yaml 0.9 (backend - YAML handling)
- @xyflow/react (frontend - topology visualization)

**Stats:**
- 19 new backend files, 20 new frontend files
- ~12,500 lines added

**Deliverables:**
- Deep VM diagnostics and root cause analysis
- Interactive topology visualization
- Live migration with full visibility and cancel support
- Security scanning and compliance scoring
- Incident correlation and war room
- Plugin system for extensibility
- Bulk operations for fleet management

---

## Phase 2: Essential Features (v0.4.0 - v0.6.0)
**Timeline: Weeks 7-14**

### v0.4.0 - Templates & Advanced Networking
**Target: Q2 2026**

- [x] VM templates and presets library (Platform CRUD, save VM as template)
- [x] Network policy summary on Platform (read-only cluster policies)
- [x] Service mesh integration (Istio/Linkerd detection on Platform)
- [x] Network observability dashboards (aggregates API + Platform mesh tab)
- [x] IP address management (`/ipam` page + API)
- [x] Multi-cluster management UI (cluster selector, registry, health)

**Deliverables:**
- Template-based VM provisioning
- Advanced network visualization
- Multi-cluster support in the UI

### v0.5.0 - Advanced Storage & Backup
**Target: Q2 2026**

- [x] Backup to S3/MinIO (policy metadata + Velero hints)
- [x] Backup scheduling and retention policies (snapshot schedules API)
- [x] One-click restore (VM snapshot restore + Velero restore on Platform)
- [x] Advanced snapshot management (VM snapshots panel, schedules)
- [x] Storage class recommendations (`GET /storage/class-recommendations`)

**Deliverables:**
- Automated VM backups
- Point-in-time recovery
- Disaster recovery capabilities

### v0.6.0 - Enhanced Monitoring & GitOps
**Target: Q3 2026**

- [x] Advanced monitoring dashboards (Grafana embed + built-in dashboard catalog API)
- [x] Grafana link in Settings (`RAGNAROK_GRAFANA_URL`)
- [x] GitOps repository registry + sync log timeline
- [x] Git as source of truth for VM definitions (clone + reconcile + drift)
- [x] Automated reconciliation (background Velero schedule sync + GitOps reconcile)
- [x] Mobile-responsive UI improvements (VM list cards, collapsible nav)

**Deliverables:**
- Customizable dashboards
- Full GitOps workflow
- Mobile-friendly interface

---

## Phase 3: Enterprise Features (v0.7.0 - v1.0.0)
**Timeline: Weeks 15-24**

### v0.7.0 - Advanced Authentication
**Target: Q3 2026**

- [x] OIDC/LDAP integration (OIDC callback, LDAP bind via env, OIDC group → role mapping)
- [x] User management UI (`/users`)
- [x] Fine-grained permission management (custom roles, extra permissions, namespace ACL, permission-aware UI)
- [x] SSO support (OIDC login path)

**Deliverables:**
- Enterprise authentication
- Advanced RBAC

### v0.8.0 - Developer Experience
**Target: Q3 2026**

- [x] CLI tool (`rgn`)
- [x] VS Code extension (scaffold — `vscode/ragnarok/`)
- [x] API client libraries (TypeScript + Python in `sdk/`; Go in `sdk/go/`; OpenAPI in `docs/openapi.yaml`)
- [x] Terraform provider (in-repo; registry publish via `scripts/publish-terraform-provider.sh`)
- [x] Ansible modules (`ansible/collections/zyvor/ragnarok`, playbooks in `ansible/playbooks/`)

**Deliverables:**
- Developer tooling ecosystem
- Infrastructure as Code support

### v1.0.0 - Production Ready
**Target: Q4 2026**

- [x] Multi-cluster support (API + UI selector; not full federation)
- [x] High availability setup (Helm/`k8s/overlays/prod` replicas + PDBs; GHCR push still required)
- [x] Performance optimization (runtime pool, fabric probe, TEE inventory caches)
- [x] Security hardening (trust policy validate, SECURITY-HARDENING.md, network policies)
- [x] Production documentation (PRODUCTION.md, confidential PRODUCTION.md)
- [x] Migration guides (MIGRATION.md, MIGRATION-CONFIDENTIAL-FABRIC.md)
- [x] Operator pattern (RagnarokInstance + RuntimePool reconciler with status conditions)

**Deliverables:**
- Production-ready release
- Enterprise-grade features
- Complete documentation
- Support for large-scale deployments

---

## Phase 4: Advanced Capabilities (v1.1.0+)
**Timeline: 2027+**

### v1.1.0 - Advanced AI
- [x] LSTM for time series prediction (EWMA hybrid at `GET /intelligence/forecast/lstm`)
- [x] Transformer models for NLP — `POST /intelligence/nlp/transformer` (self-attention intent classifier)
- [x] Reinforcement learning for auto-healing (`GET /intelligence/autoscaling/advisor` + SelfTuningEngine)
- [x] Cross-cluster resource optimization
- [x] Federated learning (`GET /intelligence/federated-learning/status`)

### v1.2.0 - Multi-Cloud
- [x] AWS EC2 integration (inventory sync + `POST /platform/multicloud/sync`)
- [x] Azure VM integration
- [x] GCP Compute integration
- [x] Unified control plane
- [x] Multi-cloud VM migration

### v1.3.0 - Advanced Networking
- [x] Traffic mirroring
- [x] Advanced load balancing
- [x] Multi-region networking

### v1.4.0 - Marketplace & Ecosystem
- [x] VM template marketplace
- [x] Community templates
- [x] Plugin marketplace (extending the v0.3.0 plugin system)

---

## Long-Term Vision (v2.0.0+)

### Advanced Security
- Intrusion detection
- Advanced compliance automation
- Zero-trust networking

### AI/ML Workloads
- GPU support
- ML framework integration
- Distributed training
- Model serving

### Edge Computing
- Edge cluster support
- IoT integration
- Low-latency deployments
- Offline capabilities

---

## Release Schedule

| Version | Target Date | Focus | Status |
|---------|-------------|-------|--------|
| v0.1.0 | Week 1 | Foundation | ✅ Complete |
| v0.2.0 | Week 3 | VM Management + AI + Console | ✅ Complete |
| v0.3.0 | Week 6 | 15 Production-Grade Features | ✅ Complete |
| v0.4.0 | Q2 2026 | Templates & Advanced Networking | ✅ Complete |
| v0.5.0 | Q2 2026 | Advanced Storage & Backup | ✅ Complete |
| v0.6.0 | Q3 2026 | Monitoring & GitOps | ✅ Complete |
| v0.7.0 | Q3 2026 | Advanced Auth | ✅ Complete |
| v0.8.0 | Q3 2026 | Developer Experience | ✅ Complete |
| v1.0.0 | Q4 2026 | Production Ready | ✅ Complete |
| v1.1.0+ | 2027+ | Ecosystem phases 16–740 | ✅ On main |

---

## Contributing to the Roadmap

We welcome feedback! To suggest features or changes:

1. Open a GitHub Discussion
2. Create a feature request issue
3. Submit a PR with roadmap updates

## Versioning Strategy

We follow Semantic Versioning (SemVer):
- **Major** (1.0.0): Breaking changes
- **Minor** (0.1.0): New features, backwards compatible
- **Patch** (0.0.1): Bug fixes

## Success Metrics

### v1.0.0 Goals
- ⭐ 1000+ GitHub stars
- 📦 100+ production deployments
- 👥 50+ contributors
- 📚 Complete documentation
- 🐛 <5 critical bugs
- ⚡ <100ms API response time
- 🎯 99.9% uptime

---

**Last Updated:** 2026-05-27
**Next Review:** 2026-06-01
