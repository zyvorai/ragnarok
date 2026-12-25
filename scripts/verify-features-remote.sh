#!/usr/bin/env bash
# ============================================================================
# verify-features-remote.sh — API smoke tests on a deployed remote host
#
# Usage:
#   ./scripts/verify-features-remote.sh [host] [user] [password]
#   DEPLOY_HOST=<host> ./scripts/verify-features-remote.sh
#
# Runs curl on the remote node against NodePorts 30061 (UI) and 30062 (API).
# ============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
SMOKE_LIB="${SCRIPT_DIR}/lib/remote-api-smoke.sh"
# shellcheck source=scripts/lib/remote-ssh.sh
source "${SCRIPT_DIR}/lib/remote-ssh.sh"

POSITIONAL=()
for arg in "$@"; do
    case "$arg" in
        --help|-h)
            echo "Usage: $0 [host] [user] [password]"
            echo "  Env: DEPLOY_HOST, DEPLOY_USER, DEPLOY_PASS, ADMIN_PASS, API_PORT, UI_PORT"
            echo "  ADMIN_PASS falls back to ~/.ragnarok/deploy-<host>.env if present (written by deploy-prod.sh/deploy-all-remote.sh); required otherwise."
            exit 0
            ;;
        *) POSITIONAL+=("$arg") ;;
    esac
done

HOST="${POSITIONAL[0]:-${DEPLOY_HOST:?set DEPLOY_HOST or pass the host as the first argument}}"
USER="${POSITIONAL[1]:-${DEPLOY_USER:?set DEPLOY_USER or pass the SSH user as the second argument}}"
PASS="${POSITIONAL[2]:-${DEPLOY_PASS:-}}"
API_PORT="${API_PORT:-30062}"
UI_PORT="${UI_PORT:-30061}"

# Load the admin password deploy-prod.sh/deploy-all-remote.sh saved for this
# host, if ADMIN_PASS wasn't already set explicitly. No hardcoded fallback --
# a stale/missing password should fail loudly, not silently try a known one.
if [ -z "${ADMIN_PASS:-}" ] && [ -f "$HOME/.ragnarok/deploy-${HOST}.env" ]; then
    # shellcheck disable=SC1090
    source "$HOME/.ragnarok/deploy-${HOST}.env"
    ADMIN_PASS="${RAGNAROK_ADMIN_PASSWORD:-}"
fi
: "${ADMIN_PASS:?ADMIN_PASS not set. Export it, or ensure ~/.ragnarok/deploy-${HOST}.env exists from a prior deploy-prod.sh/deploy-all-remote.sh run.}"

REMOTE="${USER}@${HOST}"
remote_ssh_init

[ -f "$SMOKE_LIB" ] || { echo "Missing $SMOKE_LIB"; exit 1; }

if [ -n "$PASS" ] && ! command -v sshpass &>/dev/null; then
    echo "sshpass required for password auth"
    exit 1
fi

_ssh() {
    remote_ssh "${REMOTE}" "$@"
}

echo ""
echo "════════════════════════════════════════"
echo "  Remote feature verify: ${REMOTE}"
echo "  UI:  http://${HOST}:${UI_PORT}"
echo "  API: http://${HOST}:${API_PORT}"
echo "════════════════════════════════════════"
echo ""

_ssh "kubectl get pods -n ragnarok -o wide 2>/dev/null" || true
echo ""

if ! _ssh "SMOKE_MODE=full API_BASE=http://127.0.0.1:${API_PORT} UI_BASE=http://127.0.0.1:${UI_PORT} ADMIN_PASS='${ADMIN_PASS}' bash -s" < "$SMOKE_LIB"; then
    echo ""
    echo "Remote API smoke failed."
    exit 1
fi

if [ -f "${SCRIPT_DIR}/grpc-health-remote.sh" ]; then
    echo ""
    echo "── gRPC health ──"
    DEPLOY_HOST="$HOST" DEPLOY_USER="$USER" API_PORT="$API_PORT" ADMIN_PASS="${ADMIN_PASS}" \
        bash "${SCRIPT_DIR}/grpc-health-remote.sh" "$HOST" "$USER" || exit 1
fi

if [ -f "${SCRIPT_DIR}/confidential-platform-verify.sh" ]; then
    echo ""
    echo "── Confidential platform ──"
    API_BASE="http://${HOST}:${API_PORT}" UI_BASE="http://${HOST}:${UI_PORT}" \
        ADMIN_PASS="${ADMIN_PASS}" \
        CONFIDENTIAL_SKIP_EMBEDDED_SMOKE=1 \
        bash "${SCRIPT_DIR}/confidential-platform-verify.sh" || exit 1
fi

echo ""
echo "Remote feature verify passed."
