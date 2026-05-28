#!/usr/bin/env bash
# ============================================================================
# verify-features-remote.sh — API smoke tests on a deployed remote host
#
# Usage:
#   ./scripts/verify-features-remote.sh [host] [user] [password]
#   DEPLOY_HOST=212.8.252.194 ./scripts/verify-features-remote.sh
#
# Runs curl on the remote node against NodePorts 30061 (UI) and 30062 (API).
# ============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
SMOKE_LIB="${SCRIPT_DIR}/lib/remote-api-smoke.sh"

POSITIONAL=()
for arg in "$@"; do
    case "$arg" in
        --help|-h)
            echo "Usage: $0 [host] [user] [password]"
            echo "  Env: DEPLOY_HOST, DEPLOY_USER, DEPLOY_PASS, ADMIN_PASS, API_PORT, UI_PORT"
            exit 0
            ;;
        *) POSITIONAL+=("$arg") ;;
    esac
done

HOST="${POSITIONAL[0]:-${DEPLOY_HOST:-185.165.240.5}}"
USER="${POSITIONAL[1]:-${DEPLOY_USER:-sus}}"
PASS="${POSITIONAL[2]:-${DEPLOY_PASS:-}}"
API_PORT="${API_PORT:-30062}"
UI_PORT="${UI_PORT:-30061}"

REMOTE="${USER}@${HOST}"
SSH_OPTS=(-o StrictHostKeyChecking=no)

[ -f "$SMOKE_LIB" ] || { echo "Missing $SMOKE_LIB"; exit 1; }

if [ -n "$PASS" ] && ! command -v sshpass &>/dev/null; then
    echo "sshpass required for password auth"
    exit 1
fi

_ssh() {
    if [ -n "$PASS" ]; then
        SSHPASS="$PASS" sshpass -e ssh "${SSH_OPTS[@]}" "${REMOTE}" "$@"
    else
        ssh "${SSH_OPTS[@]}" "${REMOTE}" "$@"
    fi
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

if ! _ssh "SMOKE_MODE=full API_BASE=http://127.0.0.1:${API_PORT} UI_BASE=http://127.0.0.1:${UI_PORT} ADMIN_PASS='${ADMIN_PASS:-Admin@321}' bash -s" < "$SMOKE_LIB"; then
    echo ""
    echo "Remote API smoke failed."
    exit 1
fi

if [ -f "${SCRIPT_DIR}/grpc-health-remote.sh" ]; then
    echo ""
    echo "── gRPC health ──"
    DEPLOY_HOST="$HOST" DEPLOY_USER="$USER" API_PORT="$API_PORT" \
        bash "${SCRIPT_DIR}/grpc-health-remote.sh" "$HOST" "$USER" || exit 1
fi

if [ -f "${SCRIPT_DIR}/confidential-platform-verify.sh" ]; then
    echo ""
    echo "── Confidential platform ──"
    API_BASE="http://${HOST}:${API_PORT}" UI_BASE="http://${HOST}:${UI_PORT}" \
        ADMIN_PASS="${ADMIN_PASS:-Admin@321}" \
        CONFIDENTIAL_SKIP_EMBEDDED_SMOKE=1 \
        bash "${SCRIPT_DIR}/confidential-platform-verify.sh" || exit 1
fi

echo ""
echo "Remote feature verify passed."
