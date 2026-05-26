#!/usr/bin/env bash
# ============================================================================
# enable-confidential-production.sh — Turn on SPIRE + trust enforcement on Ragnarok API
#
# Usage:
#   ./scripts/enable-confidential-production.sh --spire
#   ./scripts/enable-confidential-production.sh --spire --trust-enforce
#   ./scripts/enable-confidential-production.sh --spire --mount-agent-socket
#
# Environment:
#   RAGNAROK_NAMESPACE     default ragnarok
#   RAGNAROK_DEPLOYMENT      default ragnarok-backend
#   SPIRE_AGENT_SOCKET       default /run/spire/sockets/agent.sock
#   SPIRE_TRUST_DOMAIN       default ragnarok.zyvor.dev
# ============================================================================

set -euo pipefail

RAGNAROK_NAMESPACE="${RAGNAROK_NAMESPACE:-ragnarok}"
DEPLOYMENT="${RAGNAROK_DEPLOYMENT:-ragnarok-backend}"
SPIRE_SOCKET="${SPIRE_AGENT_SOCKET:-/run/spire/sockets/agent.sock}"
SPIRE_TRUST_DOMAIN="${SPIRE_TRUST_DOMAIN:-ragnarok.zyvor.dev}"

ENABLE_SPIRE=false
ENABLE_TRUST=false
MOUNT_SOCKET=false

for arg in "$@"; do
  case "$arg" in
    --spire) ENABLE_SPIRE=true ;;
    --trust-enforce) ENABLE_TRUST=true ;;
    --mount-agent-socket) MOUNT_SOCKET=true ;;
    -h|--help)
      sed -n '2,12p' "$0"
      exit 0
      ;;
    *) echo "Unknown option: $arg" >&2; exit 1 ;;
  esac
done

if ! $ENABLE_SPIRE && ! $ENABLE_TRUST; then
  echo "Specify --spire and/or --trust-enforce" >&2
  exit 1
fi

log() { echo "[enable-confidential] $*"; }

command -v kubectl >/dev/null 2>&1 || { echo "kubectl required" >&2; exit 1; }

ENV_ARGS=()
if $ENABLE_SPIRE; then
  ENV_ARGS+=(
    "RAGNAROK_SPIRE_ENABLED=1"
    "SPIRE_AGENT_SOCKET=${SPIRE_SOCKET}"
    "SPIRE_TRUST_DOMAIN=${SPIRE_TRUST_DOMAIN}"
  )
fi
if $ENABLE_TRUST; then
  ENV_ARGS+=("RAGNAROK_TRUST_ENFORCE=1")
fi

log "Patching ${DEPLOYMENT} env in ${RAGNAROK_NAMESPACE}..."
kubectl set env "deployment/${DEPLOYMENT}" -n "${RAGNAROK_NAMESPACE}" "${ENV_ARGS[@]}"

if $ENABLE_SPIRE && $MOUNT_SOCKET; then
  log "Note: hostPath socket mount requires privileged PSS or relaxed policy on ${RAGNAROK_NAMESPACE}"
  SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
  PATCH=""
  for candidate in \
    "${SCRIPT_DIR}/deploy/confidential/spire/ragnarok-backend-socket-patch.yaml" \
    "${SCRIPT_DIR}/../deploy/confidential/spire/ragnarok-backend-socket-patch.yaml"; do
    if [ -f "${candidate}" ]; then
      PATCH="${candidate}"
      break
    fi
  done
  if [ -n "${PATCH}" ]; then
    log "Applying SPIRE agent socket volume patch..."
    kubectl patch "deployment/${DEPLOYMENT}" -n "${RAGNAROK_NAMESPACE}" --patch-file "${PATCH}"
  else
    log "WARN: patch file missing: ${PATCH}"
  fi
fi

kubectl rollout status "deployment/${DEPLOYMENT}" -n "${RAGNAROK_NAMESPACE}" --timeout=120s
log "Done. Verify: GET /api/v1/confidential/spire/status"
