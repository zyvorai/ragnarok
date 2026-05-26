#!/usr/bin/env bash
# ============================================================================
# link-aether-composite.sh — Point Ragnarok backend at Aether for composite hub status
#
# Patches ragnarok-backend Deployment with AETHER_URL and AETHER_DASHBOARD_URL.
#
# Usage:
#   ./scripts/link-aether-composite.sh
#   AETHER_URL=http://aether.aether-system.svc.cluster.local:5090 ./scripts/link-aether-composite.sh
#   AETHER_NODE_HOST=212.8.252.194 AETHER_NODE_PORT=30090 ./scripts/link-aether-composite.sh
#
# Environment:
#   RAGNAROK_NAMESPACE   default ragnarok
#   AETHER_NAMESPACE     default aether-system
#   AETHER_URL           API base (no trailing slash); auto from in-cluster service if unset
#   AETHER_DASHBOARD_URL UI link shown on hub/login (optional)
#   AETHER_NODE_HOST     Build external URL when AETHER_URL unset (NodePort on host)
#   AETHER_NODE_PORT     default 30090
# ============================================================================

set -euo pipefail

RAGNAROK_NAMESPACE="${RAGNAROK_NAMESPACE:-ragnarok}"
AETHER_NAMESPACE="${AETHER_NAMESPACE:-aether-system}"
AETHER_NODE_PORT="${AETHER_NODE_PORT:-30090}"
DEPLOYMENT="${RAGNAROK_DEPLOYMENT:-ragnarok-backend}"

log() { echo "[link-aether] $*"; }
die() { echo "[link-aether] ERROR: $*" >&2; exit 1; }

command -v kubectl >/dev/null 2>&1 || die "kubectl required"

resolve_aether_url() {
  if [ -n "${AETHER_URL:-}" ]; then
    echo "${AETHER_URL%/}"
    return
  fi
  if kubectl get svc aether -n "${AETHER_NAMESPACE}" >/dev/null 2>&1; then
    echo "http://aether.${AETHER_NAMESPACE}.svc.cluster.local:5090"
    return
  fi
  if [ -n "${AETHER_NODE_HOST:-}" ]; then
    echo "http://${AETHER_NODE_HOST}:${AETHER_NODE_PORT}"
    return
  fi
  die "Set AETHER_URL or deploy Aether service in ${AETHER_NAMESPACE}, or set AETHER_NODE_HOST"
}

AETHER_URL="$(resolve_aether_url)"
AETHER_DASHBOARD_URL="${AETHER_DASHBOARD_URL:-${AETHER_URL}}"

log "Patching ${DEPLOYMENT} in ${RAGNAROK_NAMESPACE}"
log "  AETHER_URL=${AETHER_URL}"
log "  AETHER_DASHBOARD_URL=${AETHER_DASHBOARD_URL}"

kubectl set env "deployment/${DEPLOYMENT}" -n "${RAGNAROK_NAMESPACE}" \
  "AETHER_URL=${AETHER_URL}" \
  "AETHER_DASHBOARD_URL=${AETHER_DASHBOARD_URL}"

kubectl rollout status "deployment/${DEPLOYMENT}" -n "${RAGNAROK_NAMESPACE}" --timeout=120s

log "Verify composite status (public):"
log "  curl -s http://<api>/api/v1/confidential/composite/status | jq ."
