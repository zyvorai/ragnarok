

# Contributing to Ragnarok

Thank you for your interest in contributing to Ragnarok! This document provides guidelines and instructions for contributing.

## Code of Conduct

Be respectful, inclusive, and professional in all interactions.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/your-username/ragnarok.git`
3. Create a branch: `git checkout -b feature/your-feature-name`
4. Make your changes
5. Test thoroughly
6. Submit a pull request

## Development Setup

```bash
# Clone the repo
git clone https://github.com/ssahani/ragnarok.git
cd ragnarok

# Run setup
make setup

# Start development environment
make dev
```

## Project Structure

```
ragnarok/
├── backend/                        # Rust backend (Axum)
│   └── src/
│       ├── main.rs                 # Application entrypoint
│       ├── config/                 # Configuration module
│       ├── middleware/             # Request pipeline (auth, rate limit, audit, metrics, request ID)
│       ├── models/                 # Data models and CRD types
│       ├── routes/                 # API route handlers
│       │   ├── ai.rs               # AI endpoints (NLP, recommendations, anomalies, cost, healing, scaling)
│       │   ├── auth.rs             # Authentication endpoints
│       │   ├── console.rs          # WebSocket console proxy
│       │   ├── metrics.rs          # Prometheus metrics + capacity planning
│       │   ├── vms.rs              # VM lifecycle endpoints
│       │   ├── networks.rs         # Network management
│       │   ├── storage.rs          # Storage management
│       │   ├── state.rs            # State intelligence endpoints
│       │   ├── root_cause.rs       # Root cause analysis endpoints
│       │   ├── changes.rs          # Change tracking / drift detection endpoints
│       │   ├── topology.rs         # VM topology graph endpoints
│       │   ├── migration.rs        # Live migration endpoints
│       │   ├── security.rs         # Security scanning endpoints
│       │   ├── developer.rs        # Developer mode (YAML, pod details) endpoints
│       │   ├── guest.rs            # Guest agent endpoints
│       │   ├── network_debug.rs    # Network deep debugging endpoints
│       │   ├── storage_intel.rs    # Storage intelligence endpoints
│       │   ├── incidents.rs        # Incident management endpoints
│       │   ├── bulk.rs             # Bulk operations endpoint
│       │   └── plugins.rs          # Plugin registry endpoints
│       └── services/               # Business logic services
│           ├── vm_service.rs
│           ├── auth_service.rs
│           ├── metrics_service.rs
│           ├── event_service.rs            # Kubernetes event aggregation
│           ├── state_intelligence.rs       # VM state explanation
│           ├── root_cause_service.rs       # Root cause analysis
│           ├── topology_service.rs         # Topology graph building
│           ├── migration_service.rs        # Live migration management
│           ├── change_tracker.rs           # Change history & drift detection
│           ├── security_service.rs         # Security scanning & scoring
│           ├── guest_agent_service.rs      # QEMU Guest Agent integration
│           ├── network_debug_service.rs    # Network diagnostics
│           ├── storage_intelligence.rs     # Volume analysis & health scoring
│           ├── incident_service.rs         # Incident correlation
│           └── plugin_service.rs           # Plugin lifecycle management
├── frontend/                       # React + TypeScript frontend
│   └── src/
│       ├── components/
│       │   ├── ai/                 # AI feature components
│       │   ├── ui/                 # Reusable UI components
│       │   ├── vm/                 # VM-specific components
│       │   │   ├── VmOverviewTab.tsx
│       │   │   ├── VmMetricsTab.tsx
│       │   │   ├── VmNetworkTab.tsx
│       │   │   ├── VmStorageTab.tsx
│       │   │   ├── VmDiagnosisTab.tsx      # Root cause & state intelligence
│       │   │   ├── VmTopologyTab.tsx        # Interactive topology graph
│       │   │   ├── VmChangesTab.tsx         # Change history & drift
│       │   │   ├── VmDeveloperTab.tsx       # Raw YAML & pod details
│       │   │   └── VmActions.tsx
│       │   ├── VmConsole.tsx
│       │   ├── VmCreateWizard.tsx
│       │   ├── IncidentBanner.tsx           # Cluster-wide incident alert
│       │   └── Layout.tsx
│       ├── pages/
│       │   ├── Dashboard.tsx
│       │   ├── VmList.tsx                   # With bulk operations
│       │   ├── VmDetail.tsx                 # 9 tabs
│       │   ├── Networks.tsx
│       │   ├── Storage.tsx
│       │   ├── Metrics.tsx
│       │   ├── AiDashboard.tsx
│       │   ├── Login.tsx
│       │   ├── Security.tsx                 # Security & Compliance
│       │   ├── Incidents.tsx                # Incident War Room
│       │   ├── Plugins.tsx                  # Plugin Management
│       │   └── NotFound.tsx
│       ├── services/
│       │   └── api.ts                       # API client (60+ endpoints)
│       └── utils/
│           └── vm.ts
├── charts/                         # Helm charts
│   └── ragnarok/
├── k8s/                            # Kubernetes manifests
│   ├── base/
│   └── overlays/
├── docs/                           # Documentation
├── scripts/                        # Build and deploy scripts
└── .github/                        # GitHub Actions workflows
```

## Coding Standards

### Backend (Rust)

- Follow Rust standard formatting: `cargo fmt`
- Run clippy: `cargo clippy`
- Write tests for new features
- Use meaningful variable names
- Add documentation comments for public APIs

Example:
```rust
/// Creates a new VirtualMachine in Kubernetes
///
/// # Arguments
/// * `client` - Kubernetes client
/// * `namespace` - Target namespace
/// * `vm` - VirtualMachine spec
///
/// # Returns
/// Created VirtualMachine or error
pub async fn create_vm(
    client: Client,
    namespace: &str,
    vm: VirtualMachine,
) -> Result<VirtualMachine> {
    // Implementation
}
```

### Frontend (React/TypeScript)

- Use TypeScript for type safety
- Follow ESLint rules: `npm run lint`
- Format code: `npm run format`
- Use functional components with hooks
- Write meaningful prop types

Example:
```typescript
interface VmCardProps {
  vm: VirtualMachine
  onStart: (id: string) => void
  onStop: (id: string) => void
}

export function VmCard({ vm, onStart, onStop }: VmCardProps) {
  // Component implementation
}
```

## Testing

### Backend Tests

```bash
cd backend
cargo test
```

### Frontend Tests

```bash
cd frontend
npm test
```

### Integration Tests

```bash
# Deploy to test cluster
make deploy-dev

# Run integration tests
./scripts/integration-tests.sh
```

## Pull Request Process

1. **Create a focused PR**
   - One feature or bug fix per PR
   - Keep changes small and reviewable

2. **Write a clear description**
   - What does this PR do?
   - Why is this change needed?
   - How has it been tested?

3. **Ensure CI passes**
   - All tests must pass
   - Code must be formatted
   - No linting errors

4. **Request review**
   - Tag relevant maintainers
   - Respond to feedback promptly

5. **Update documentation**
   - Update README if needed
   - Add/update API docs
   - Update CHANGELOG.md

## Commit Messages

Follow conventional commits format:

```
<type>(<scope>): <subject>

<body>

<footer>
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting)
- `refactor`: Code refactoring
- `test`: Test changes
- `chore`: Build/tooling changes

Examples:
```
feat(backend): add VM snapshot support

Implemented snapshot creation and restoration for VirtualMachines
using KubeVirt snapshot API.

Closes #123
```

```
fix(frontend): correct memory usage calculation

Memory was displayed in MB instead of GB. Fixed conversion factor.
```

## Feature Requests

1. Check existing issues first
2. Create a detailed issue describing:
   - The problem you're solving
   - Proposed solution
   - Alternatives considered
   - Implementation notes (if any)

## Bug Reports

Include:
- Ragnarok version
- Kubernetes version
- KubeVirt version
- Steps to reproduce
- Expected behavior
- Actual behavior
- Logs/screenshots

## Documentation

- Update docs/ for architectural changes
- Update README.md for user-facing changes
- Add inline comments for complex logic
- Update API documentation

## Release Process

1. Update version in:
   - `backend/Cargo.toml`
   - `frontend/package.json`
   - `README.md`

2. Update CHANGELOG.md

3. Create release tag:
   ```bash
   git tag -a v0.3.0 -m "Release v0.3.0"
   git push origin v0.3.0
   ```

4. GitHub Actions will build and publish images

## Community

- GitHub Discussions for questions
- GitHub Issues for bugs and features
- Pull Requests for contributions

## License

By contributing, you agree that your contributions will be licensed under Apache License 2.0.

## Questions?

Feel free to ask questions in GitHub Discussions or open an issue!

Thank you for contributing to Ragnarok!
