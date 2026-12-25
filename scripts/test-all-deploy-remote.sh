#!/usr/bin/env bash
# ============================================================================
# test-all-deploy-remote.sh — Local tests, remote deploy, remote API verify
#
# Usage:
#   ./scripts/test-all-deploy-remote.sh [host] [user] [password] [flags]
#   DEPLOY_HOST=<host> ./scripts/test-all-deploy-remote.sh --quick
#
# Flags:
#   --quick         Pass to deploy-all-remote (skip compile/images)
#   --with-deps     Pass to deploy-all-remote (bootstrap host)
#   --skip-local    Skip cargo test + npm test:auth
#   --skip-deploy   Skip deploy-all-remote
#   --skip-verify   Skip verify-features-remote
#   --e2e           Run targeted Playwright specs (mocked, local preview)
# ============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

SKIP_LOCAL=false
SKIP_DEPLOY=false
SKIP_VERIFY=false
RUN_E2E=false
DEPLOY_ARGS=()
POSITIONAL=()

for arg in "$@"; do
    case "$arg" in
        --skip-local) SKIP_LOCAL=true ;;
        --skip-deploy) SKIP_DEPLOY=true ;;
        --skip-verify) SKIP_VERIFY=true ;;
        --e2e) RUN_E2E=true ;;
        --quick|--fast|--with-deps|--deps-only|--build-only|--uninstall)
            DEPLOY_ARGS+=("$arg")
            ;;
        --help|-h)
            echo "Usage: $0 [host] [user] [password] [--quick] [--with-deps] [--skip-local] [--skip-deploy] [--skip-verify] [--e2e]"
            exit 0
            ;;
        *) POSITIONAL+=("$arg") ;;
    esac
done

HOST="${POSITIONAL[0]:-${DEPLOY_HOST:?set DEPLOY_HOST or pass the host as the first argument}}"
USER="${POSITIONAL[1]:-${DEPLOY_USER:?set DEPLOY_USER or pass the SSH user as the second argument}}"
PASS="${POSITIONAL[2]:-${DEPLOY_PASS:-}}"

timestamp() { date +"%H:%M:%S"; }
log() { echo "[$(timestamp)] $*"; }

RUN_STARTED=$(date +%s)

echo ""
echo "════════════════════════════════════════"
echo "  Ragnarok: test → deploy → verify"
echo "  Target: ${USER}@${HOST}"
echo "════════════════════════════════════════"
echo ""

if ! $SKIP_LOCAL; then
    log "Phase 1/5: backend tests (cargo test)"
    (cd "$REPO_DIR/backend" && cargo test)

    log "Phase 2/5: frontend auth tests (npm run test:auth)"
    (cd "$REPO_DIR/frontend" && npm run test:auth)

    if $RUN_E2E; then
        log "Phase 3/5: Playwright permission/MFA specs (mocked)"
        (cd "$REPO_DIR/frontend" && npm run build)
        (cd "$REPO_DIR/e2e" && npm ci && npx playwright install chromium)
        (cd "$REPO_DIR/frontend" && npm run preview -- --host 127.0.0.1 --port 4173 &)
        sleep 2
        npx wait-on "http://127.0.0.1:4173" --timeout 60000
        (cd "$REPO_DIR/e2e" && BASE_URL=http://127.0.0.1:4173 npx playwright test \
            tests/permissions-viewer.spec.ts \
            tests/permissions-developer.spec.ts \
            tests/permissions-forbidden-toast.spec.ts \
            tests/permissions-mfa.spec.ts \
            tests/settings-sessions.spec.ts \
            tests/confidential-hub-kata.spec.ts)
        pkill -f "vite preview.*4173" 2>/dev/null || true
    else
        log "Phase 3/5: e2e skipped (use --e2e to run permission/MFA specs)"
    fi
else
    log "Phases 1–3: local tests skipped (--skip-local)"
fi

if ! $SKIP_DEPLOY; then
    log "Phase 4/5: remote deploy"
    export ENABLE_GRPC="${ENABLE_GRPC:-1}"
    DEPLOY_CMD=("$SCRIPT_DIR/deploy-all-remote.sh" "$HOST" "$USER")
    [ -n "$PASS" ] && DEPLOY_CMD+=("$PASS")
    DEPLOY_CMD+=("${DEPLOY_ARGS[@]}")
    "${DEPLOY_CMD[@]}"
else
    log "Phase 4/5: deploy skipped (--skip-deploy)"
fi

if ! $SKIP_VERIFY; then
    log "Phase 5/5: remote feature verify"
    VERIFY_CMD=("$SCRIPT_DIR/verify-features-remote.sh" "$HOST" "$USER")
    [ -n "$PASS" ] && VERIFY_CMD+=("$PASS")
    "${VERIFY_CMD[@]}"
else
    log "Phase 5/5: verify skipped (--skip-verify)"
fi

ELAPSED=$(( $(date +%s) - RUN_STARTED ))
echo ""
echo "════════════════════════════════════════"
echo "  Pipeline complete (${ELAPSED}s)"
echo "  UI:  http://${HOST}:${UI_PORT:-30061}"
echo "  API: http://${HOST}:${API_PORT:-30062}"
echo "════════════════════════════════════════"
echo ""
