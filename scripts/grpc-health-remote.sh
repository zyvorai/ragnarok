#!/usr/bin/env bash
# Verify gRPC is enabled on the remote Ragnarok backend (REST status + in-pod listen check).
#
# Usage:
#   ./scripts/grpc-health-remote.sh [host] [user]

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
# shellcheck source=scripts/lib/remote-ssh.sh
source "${SCRIPT_DIR}/lib/remote-ssh.sh"

HOST="${1:-${DEPLOY_HOST:?set DEPLOY_HOST or pass the host as the first argument}}"
USER="${2:-${DEPLOY_USER:?set DEPLOY_USER or pass the SSH user as the second argument}}"
API_PORT="${API_PORT:-30062}"
ADMIN_USER="${ADMIN_USER:-admin}"
: "${ADMIN_PASS:?ADMIN_PASS not set. Export it, or ensure ~/.ragnarok/deploy-${HOST}.env exists from a prior deploy-prod.sh/deploy-all-remote.sh run.}"
REMOTE="${USER}@${HOST}"
remote_ssh_init

fail() { echo "FAIL: $*" >&2; exit 1; }
ok() { echo "  OK: $*"; }

_ssh() {
  remote_ssh "${REMOTE}" "$@"
}

echo "=== gRPC health verify (${REMOTE}) ==="

token=$(curl -sf -X POST "http://${HOST}:${API_PORT}/api/v1/auth/login" \
  -H 'Content-Type: application/json' \
  -d "{\"username\":\"${ADMIN_USER}\",\"password\":\"${ADMIN_PASS}\"}" \
  | python3 -c "import sys,json; print(json.load(sys.stdin)['token'])") || fail "login"

status=$(curl -sf -H "Authorization: Bearer ${token}" \
  "http://${HOST}:${API_PORT}/api/v1/platform/v5/api-unification/grpc")
echo "${status}" | python3 -c "
import json,sys
d=json.load(sys.stdin).get('data',{})
assert d.get('enabled') is True, 'gRPC not enabled on backend'
print('  enabled:', d.get('enabled'))
print('  listen:', d.get('listenAddr'))
"
ok "GET /platform/v5/api-unification/grpc reports enabled"

env_check=$(_ssh "kubectl exec -n ragnarok deploy/ragnarok-backend -- printenv RAGNAROK_GRPC_ENABLED 2>/dev/null" || echo "")
[ "$env_check" = "1" ] || fail "RAGNAROK_GRPC_ENABLED != 1 in backend pod"
ok "backend pod RAGNAROK_GRPC_ENABLED=1"

listen=$(_ssh "kubectl exec -n ragnarok deploy/ragnarok-backend -- sh -c '
  port_hex=\$(printf \"%04X\" 50051)
  if command -v ss >/dev/null 2>&1; then
    ss -lnt 2>/dev/null | grep -F \":50051\"
  elif command -v netstat >/dev/null 2>&1; then
    netstat -lnt 2>/dev/null | grep -F \":50051\"
  elif [ -r /proc/net/tcp ]; then
    grep -i \":\${port_hex}\" /proc/net/tcp
  else
    exit 1
  fi
'" || true)
if [ -z "$listen" ]; then
  fail "port 50051 not listening in backend pod"
fi
ok "backend pod listening on 50051"

if [ "${CHECK_GRPC_IN_CLUSTER:-1}" = "1" ]; then
  proto="${REPO_DIR}/backend/proto/platform.proto"
  [ -f "$proto" ] || fail "missing $proto for in-cluster gRPC probe"

  remote_scp "$proto" "${REMOTE}:/tmp/ragnarok-grpc-proto-platform.proto" >/dev/null
  _ssh "kubectl create configmap ragnarok-grpc-proto \
    --from-file=platform.proto=/tmp/ragnarok-grpc-proto-platform.proto \
    -n ragnarok --dry-run=client -o yaml | kubectl apply -f -" >/dev/null

  # Detached run + explicit wait-for-Ready, rather than `run --rm -i` attaching
  # during pod creation: on a cold node the grpcurl image pull alone can take
  # longer than the attach window, so the interactive stream captures nothing
  # (or a generic exec-session banner some clusters inject) instead of the
  # actual probe output -- a false FAIL, not a real gRPC problem.
  _ssh "kubectl delete pod ragnarok-grpc-probe -n ragnarok --ignore-not-found >/dev/null 2>&1" || true
  _ssh "kubectl run ragnarok-grpc-probe --restart=Never -n ragnarok \
    --labels=app=ragnarok-grpc-probe \
    --image=fullstorydev/grpcurl:v1.9.1 \
    --overrides='{\"spec\":{\"securityContext\":{\"runAsNonRoot\":true,\"runAsUser\":65532,\"seccompProfile\":{\"type\":\"RuntimeDefault\"}},\"volumes\":[{\"name\":\"proto\",\"configMap\":{\"name\":\"ragnarok-grpc-proto\"}}],\"containers\":[{\"name\":\"grpcurl\",\"image\":\"fullstorydev/grpcurl:v1.9.1\",\"args\":[\"-plaintext\",\"-import-path\",\"/proto\",\"-proto\",\"platform.proto\",\"-d\",\"{}\",\"ragnarok-grpc:50051\",\"ragnarok.platform.v1.PlatformService/Health\"],\"volumeMounts\":[{\"name\":\"proto\",\"mountPath\":\"/proto\",\"readOnly\":true}],\"securityContext\":{\"allowPrivilegeEscalation\":false,\"capabilities\":{\"drop\":[\"ALL\"]}}}]}}'" >/dev/null
  _ssh "kubectl wait --for=condition=Ready pod/ragnarok-grpc-probe -n ragnarok --timeout=60s" >/dev/null 2>&1 || true
  probe=$(_ssh "kubectl logs ragnarok-grpc-probe -n ragnarok 2>&1" || true)
  _ssh "kubectl delete pod ragnarok-grpc-probe -n ragnarok --ignore-not-found >/dev/null 2>&1" || true
  if echo "$probe" | grep -q '"status"[[:space:]]*:[[:space:]]*"ok"'; then
    ok "in-cluster PlatformService/Health returned ok"
  elif echo "$probe" | grep -qi 'does not support the reflection API'; then
    ok "in-cluster grpcurl connected (reflection disabled)"
  else
    echo "$probe" | tail -8 >&2
    fail "in-cluster gRPC probe failed"
  fi
fi

echo "=== gRPC health verify passed ==="
