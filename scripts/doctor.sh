#!/bin/bash
# ============================================================================
# doctor.sh — KubeVM Studio system readiness diagnostics
# ============================================================================
# Checks all prerequisites and reports status.
#
# Usage:
#   ./scripts/doctor.sh          # full check
#   ./scripts/doctor.sh --quick  # skip slow checks (K8s connectivity)
# ============================================================================

set -euo pipefail

QUICK="${1:-}"
OK=0; FAIL=0; WARN=0

pass() { echo "  ✅ $*"; OK=$((OK + 1)); }
fail() { echo "  ❌ $*"; FAIL=$((FAIL + 1)); }
skip() { echo "  ⚠️  $*"; WARN=$((WARN + 1)); }
hdr()  { echo ""; echo "  ── $* ──"; }

echo ""
echo "  ╔══════════════════════════════════════════════════╗"
echo "  ║     🩺 KubeVM Studio — System Diagnostics        ║"
echo "  ╚══════════════════════════════════════════════════╝"
echo ""

# ── OS & Architecture ──
hdr "System"
if [ -f /etc/os-release ]; then
    # shellcheck disable=SC1091
    . /etc/os-release
    pass "OS: ${PRETTY_NAME:-$ID} ($(uname -m))"
else
    fail "Cannot detect OS"
fi

# CPU virtualization
if grep -qE 'vmx|svm' /proc/cpuinfo 2>/dev/null; then
    pass "Hardware virtualization: supported"
else
    skip "Hardware virtualization: not detected (emulation only)"
fi

# KVM
if [ -e /dev/kvm ]; then
    pass "/dev/kvm: available"
else
    skip "/dev/kvm: not available"
fi

# ── Build Tools ──
hdr "Build Tools"

# Rust
if command -v rustc &>/dev/null; then
    pass "rustc: $(rustc --version)"
else
    fail "rustc: NOT FOUND (install: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh)"
fi

if command -v cargo &>/dev/null; then
    pass "cargo: $(cargo --version)"
else
    fail "cargo: NOT FOUND"
fi

# Node.js
if command -v node &>/dev/null; then
    local_ver=$(node --version | tr -d 'v')
    major=$(echo "$local_ver" | cut -d. -f1)
    if [ "$major" -ge 18 ]; then
        pass "node: $(node --version)"
    else
        skip "node: $(node --version) (v18+ recommended)"
    fi
else
    fail "node: NOT FOUND (install: sudo ./scripts/install-deps.sh --node)"
fi

if command -v npm &>/dev/null; then
    pass "npm: $(npm --version)"
else
    fail "npm: NOT FOUND"
fi

# Build essentials
for tool in gcc make pkg-config git; do
    if command -v "$tool" &>/dev/null; then
        pass "$tool: $(command -v "$tool")"
    else
        fail "$tool: NOT FOUND"
    fi
done

# OpenSSL dev headers
if pkg-config --exists openssl 2>/dev/null; then
    pass "openssl-dev: $(pkg-config --modversion openssl)"
elif [ -f /usr/include/openssl/ssl.h ]; then
    pass "openssl-dev: headers found"
else
    fail "openssl-dev: NOT FOUND (dnf install openssl-devel / apt install libssl-dev)"
fi

# ── Kubernetes Tools ──
hdr "Kubernetes"

if command -v kubectl &>/dev/null; then
    pass "kubectl: $(kubectl version --client --short 2>/dev/null || kubectl version --client 2>/dev/null | head -1)"
else
    fail "kubectl: NOT FOUND"
fi

if command -v helm &>/dev/null; then
    pass "helm: $(helm version --short 2>/dev/null)"
else
    skip "helm: not installed (optional)"
fi

if command -v virtctl &>/dev/null; then
    pass "virtctl: $(command -v virtctl)"
else
    skip "virtctl: not installed (optional — install with: ./scripts/install-deps.sh --virtctl)"
fi

if command -v k3s &>/dev/null; then
    pass "k3s: $(k3s --version 2>/dev/null | head -1)"
else
    skip "k3s: not installed (optional — install with: ./scripts/install-deps.sh --k3s)"
fi

# ── Container Runtime ──
hdr "Container Runtime"

if command -v docker &>/dev/null; then
    pass "docker: $(docker --version)"
elif command -v podman &>/dev/null; then
    pass "podman: $(podman --version)"
else
    skip "No container runtime found (docker or podman)"
fi

# ── Kubernetes Cluster (skip in quick mode) ──
if [ "$QUICK" != "--quick" ]; then
    hdr "Cluster Connectivity"

    if kubectl cluster-info &>/dev/null 2>&1; then
        pass "Kubernetes cluster: connected"

        # Node status
        ready_nodes=$(kubectl get nodes --no-headers 2>/dev/null | grep -c " Ready" || echo 0)
        if [ "$ready_nodes" -gt 0 ]; then
            pass "Nodes: $ready_nodes ready"
        else
            fail "Nodes: none ready"
        fi

        # KubeVirt
        if kubectl get namespace kubevirt &>/dev/null 2>&1; then
            pass "KubeVirt namespace: exists"
            kv_phase=$(kubectl get kv kubevirt -n kubevirt -o jsonpath='{.status.phase}' 2>/dev/null || echo "unknown")
            if [ "$kv_phase" = "Deployed" ]; then
                pass "KubeVirt: $kv_phase"
            else
                skip "KubeVirt phase: $kv_phase (expected: Deployed)"
            fi
        else
            skip "KubeVirt: not installed (install with: ./scripts/install-deps.sh --kubevirt)"
        fi

        # KubeVM Studio namespace
        if kubectl get namespace kubevm-studio &>/dev/null 2>&1; then
            pass "kubevm-studio namespace: exists"
            pods=$(kubectl get pods -n kubevm-studio --no-headers 2>/dev/null | wc -l)
            running=$(kubectl get pods -n kubevm-studio --no-headers 2>/dev/null | grep -c "Running" || echo 0)
            pass "Pods: $running/$pods running"
        else
            skip "kubevm-studio namespace: not deployed yet"
        fi
    else
        skip "Kubernetes cluster: not connected"
    fi
fi

# ── Project Files ──
hdr "Project"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

if [ -f "$REPO_DIR/backend/Cargo.toml" ]; then
    pass "Backend: $REPO_DIR/backend/Cargo.toml"
else
    fail "Backend Cargo.toml not found"
fi

if [ -f "$REPO_DIR/frontend/package.json" ]; then
    pass "Frontend: $REPO_DIR/frontend/package.json"
else
    fail "Frontend package.json not found"
fi

if [ -f "$REPO_DIR/backend/target/release/kubevm-studio-backend" ]; then
    local_size=$(ls -lh "$REPO_DIR/backend/target/release/kubevm-studio-backend" | awk '{print $5}')
    pass "Backend binary: $local_size"
else
    skip "Backend binary: not built (run: cd backend && cargo build --release)"
fi

if [ -d "$REPO_DIR/frontend/dist" ]; then
    local_count=$(find "$REPO_DIR/frontend/dist" -type f | wc -l)
    pass "Frontend dist: $local_count files"
else
    skip "Frontend dist: not built (run: cd frontend && npm run build)"
fi

# ── Summary ──
echo ""
echo "  ════════════════════════════════════════════════════"
if [ $FAIL -eq 0 ]; then
    echo "  ✅ All checks passed: $OK ok, $WARN warnings"
else
    echo "  ⚠️  $OK passed, $FAIL failed, $WARN warnings"
fi
echo "  ════════════════════════════════════════════════════"
echo ""

exit $FAIL
