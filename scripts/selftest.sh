#!/bin/bash
# ============================================================================
# selftest.sh — Ragnarok post-installation verification
# ============================================================================
# Validates that Ragnarok is correctly built and operational.
#
# Usage:
#   ./scripts/selftest.sh          # full test
#   ./scripts/selftest.sh --quick  # skip K8s integration checks
# ============================================================================

set -euo pipefail

QUICK="${1:-}"
PASS=0; FAIL=0; SKIP=0

ok()   { echo "  ✅ PASS: $*"; PASS=$((PASS + 1)); }
fail() { echo "  ❌ FAIL: $*"; FAIL=$((FAIL + 1)); }
skip() { echo "  ⏭️  SKIP: $*"; SKIP=$((SKIP + 1)); }

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

echo ""
echo "  ╔══════════════════════════════════════════════════╗"
echo "  ║     🧪 Ragnarok — Self Test                 ║"
echo "  ╚══════════════════════════════════════════════════╝"
echo ""

# ── Backend binary ──
echo "  ── Backend ──"

BACKEND_BIN="$REPO_DIR/backend/target/release/ragnarok-backend"
if [ -f "$BACKEND_BIN" ]; then
    ok "Binary exists: $(ls -lh "$BACKEND_BIN" | awk '{print $5}')"
else
    fail "Binary not found: $BACKEND_BIN"
fi

# Check if Cargo.toml is valid
if command -v cargo &>/dev/null; then
    if (cd "$REPO_DIR/backend" && cargo check --quiet 2>/dev/null); then
        ok "cargo check passes"
    else
        fail "cargo check failed"
    fi
else
    skip "cargo not installed"
fi

# Check backend Rust tests (if cargo available)
if command -v cargo &>/dev/null && [ "$QUICK" != "--quick" ]; then
    if (cd "$REPO_DIR/backend" && cargo test --quiet 2>/dev/null); then
        ok "cargo test passes"
    else
        fail "cargo test failed"
    fi
else
    skip "Backend tests (use full mode)"
fi

# ── Frontend ──
echo ""
echo "  ── Frontend ──"

if [ -f "$REPO_DIR/frontend/package.json" ]; then
    ok "package.json exists"
else
    fail "package.json not found"
fi

if [ -d "$REPO_DIR/frontend/dist" ]; then
    file_count=$(find "$REPO_DIR/frontend/dist" -type f | wc -l)
    if [ "$file_count" -gt 0 ]; then
        ok "Frontend built: $file_count files in dist/"
    else
        fail "Frontend dist/ is empty"
    fi
    if [ -f "$REPO_DIR/frontend/dist/index.html" ]; then
        ok "index.html exists"
    else
        fail "index.html missing from dist/"
    fi
else
    fail "Frontend not built (dist/ missing)"
fi

if [ -d "$REPO_DIR/frontend/node_modules" ]; then
    ok "node_modules present"
else
    skip "node_modules not installed (run: npm ci)"
fi

# ── Configuration files ──
echo ""
echo "  ── Config & Manifests ──"

for f in k8s/base/backend-deployment.yaml k8s/base/frontend-deployment.yaml \
         k8s/base/namespace.yaml k8s/base/rbac.yaml k8s/base/network-policies.yaml \
         k8s/extras/kubevirt-vms-alltraffic-networkpolicy.yaml k8s/extras/cilium-cnp-kubevirt-vms.yaml \
         charts/ragnarok/Chart.yaml charts/ragnarok/values.yaml; do
    if [ -f "$REPO_DIR/$f" ]; then
        ok "$f"
    else
        fail "$f missing"
    fi
done

# ── Scripts ──
echo ""
echo "  ── Scripts ──"

for s in scripts/install-deps.sh scripts/deploy-remote.sh scripts/deploy-all-remote.sh scripts/deploy.sh \
         scripts/test-all-deploy-remote.sh scripts/verify-features-remote.sh \
         scripts/lib/remote-api-smoke.sh scripts/ragnarok.sh scripts/doctor.sh scripts/selftest.sh; do
    if [ -f "$REPO_DIR/$s" ] && [ -r "$REPO_DIR/$s" ]; then
        ok "$s"
    else
        fail "$s missing or not readable"
    fi
done

# ── Kubernetes integration (skip in quick mode) ──
if [ "$QUICK" != "--quick" ] && command -v kubectl &>/dev/null; then
    echo ""
    echo "  ── Kubernetes Integration ──"

    if kubectl cluster-info &>/dev/null 2>&1; then
        ok "Cluster connected"

        # Check namespace
        if kubectl get namespace ragnarok &>/dev/null 2>&1; then
            ok "Namespace ragnarok exists"

            # Check deployments
            for dep in ragnarok-backend ragnarok-frontend; do
                if kubectl get deployment "$dep" -n ragnarok &>/dev/null 2>&1; then
                    replicas=$(kubectl get deployment "$dep" -n ragnarok -o jsonpath='{.status.readyReplicas}' 2>/dev/null || echo "0")
                    desired=$(kubectl get deployment "$dep" -n ragnarok -o jsonpath='{.spec.replicas}' 2>/dev/null || echo "?")
                    if [ "${replicas:-0}" -gt 0 ]; then
                        ok "$dep: $replicas/$desired ready"
                    else
                        fail "$dep: 0/$desired ready"
                    fi
                else
                    fail "$dep: not found"
                fi
            done

            # Check secrets
            if kubectl get secret ragnarok-secrets -n ragnarok &>/dev/null 2>&1; then
                ok "Secret ragnarok-secrets exists"
            else
                fail "Secret ragnarok-secrets missing"
            fi

            # Health endpoint via port-forward
            pf_port=19090
            kubectl port-forward -n ragnarok svc/ragnarok-backend "${pf_port}:5010" &>/dev/null &
            pf_pid=$!
            sleep 2
            health=$(curl -sf "http://localhost:${pf_port}/health" 2>/dev/null || echo "")
            kill "$pf_pid" 2>/dev/null || true
            wait "$pf_pid" 2>/dev/null || true
            if echo "$health" | grep -q "healthy"; then
                ok "Backend /health: healthy"
            else
                fail "Backend /health: unreachable"
            fi
        else
            skip "Namespace ragnarok not deployed"
        fi
    else
        skip "Kubernetes cluster not connected"
    fi
else
    skip "Kubernetes integration checks (use full mode with cluster access)"
fi

# ── Summary ──
TOTAL=$((PASS + FAIL + SKIP))
echo ""
echo "  ════════════════════════════════════════════════════"
echo "  Results: $PASS passed, $FAIL failed, $SKIP skipped (total: $TOTAL)"
if [ $FAIL -eq 0 ]; then
    echo "  ✅ All tests passed!"
else
    echo "  ⚠️  $FAIL test(s) failed"
fi
echo "  ════════════════════════════════════════════════════"
echo ""

exit $FAIL
