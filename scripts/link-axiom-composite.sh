#!/usr/bin/env bash
# ============================================================================
# link-axiom-composite.sh — Point Ragnarok backend at Axiom for composite hub status
#
# Patches ragnarok-backend Deployment with AXIOM_URL and AXIOM_DASHBOARD_URL.
#
# Usage:
#   ./scripts/link-axiom-composite.sh
#   AXIOM_URL=http://axiom.axiom-system.svc.cluster.local:5090 ./scripts/link-axiom-composite.sh
#   AXIOM_NODE_HOST=212.8.252.194 AXIOM_NODE_PORT=30090 ./scripts/link-axiom-composite.sh
#
# Environment:
#   RAGNAROK_NAMESPACE   default ragnarok
#   AXIOM_NAMESPACE     default axiom-system
#   AXIOM_URL           API base (no trailing slash); auto from in-cluster service if unset
#   AXIOM_DASHBOARD_URL UI link shown on hub/login (optional)
#   AXIOM_NODE_HOST     Build external URL when AXIOM_URL unset (NodePort on host)
#   AXIOM_NODE_PORT     default 30090
# ============================================================================

set -euo pipefail

RAGNAROK_NAMESPACE="${RAGNAROK_NAMESPACE:-ragnarok}"
AXIOM_NAMESPACE="${AXIOM_NAMESPACE:-axiom-system}"
AXIOM_NODE_PORT="${AXIOM_NODE_PORT:-30090}"
DEPLOYMENT="${RAGNAROK_DEPLOYMENT:-ragnarok-backend}"

log() { echo "[link-axiom] $*"; }
die() { echo "[link-axiom] ERROR: $*" >&2; exit 1; }

command -v kubectl >/dev/null 2>&1 || die "kubectl required"

resolve_axiom_url() {
  if [ -n "${AXIOM_URL:-}" ]; then
    echo "${AXIOM_URL%/}"
    return
  fi
  if kubectl get svc axiom -n "${AXIOM_NAMESPACE}" >/dev/null 2>&1; then
    echo "http://axiom.${AXIOM_NAMESPACE}.svc.cluster.local:5090"
    return
  fi
  if [ -n "${AXIOM_NODE_HOST:-}" ]; then
    echo "http://${AXIOM_NODE_HOST}:${AXIOM_NODE_PORT}"
    return
  fi
  die "Set AXIOM_URL or deploy Axiom service in ${AXIOM_NAMESPACE}, or set AXIOM_NODE_HOST"
}

AXIOM_URL="$(resolve_axiom_url)"
AXIOM_DASHBOARD_URL="${AXIOM_DASHBOARD_URL:-${AXIOM_URL}}"

log "Patching ${DEPLOYMENT} in ${RAGNAROK_NAMESPACE}"
log "  AXIOM_URL=${AXIOM_URL}"
log "  AXIOM_DASHBOARD_URL=${AXIOM_DASHBOARD_URL}"

kubectl set env "deployment/${DEPLOYMENT}" -n "${RAGNAROK_NAMESPACE}" \
  "AXIOM_URL=${AXIOM_URL}" \
  "AXIOM_DASHBOARD_URL=${AXIOM_DASHBOARD_URL}"

kubectl rollout status "deployment/${DEPLOYMENT}" -n "${RAGNAROK_NAMESPACE}" --timeout=120s

log "Verify composite status (public):"
log "  curl -s http://<api>/api/v1/confidential/composite/status | jq ."
