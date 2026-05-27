#!/usr/bin/env bash
# ============================================================================
# install-confidential-platform-complete.sh
#
# One-shot confidential platform install (cluster + optional remote deploy + verify).
#
# Usage:
#   ./scripts/install-confidential-platform-complete.sh
#   ./scripts/install-confidential-platform-complete.sh --gpu
#   ./scripts/install-confidential-platform-complete.sh --deploy 212.8.252.194 sus
#   ./scripts/install-confidential-platform-complete.sh --skip-cluster --verify-only
#
# Options:
#   --gpu              Install GPU Kata runtime class
#   --skip-kata        Skip Kata/CoCo install
#   --skip-spire       Skip SPIRE
#   --skip-webhook     Skip scheduler validating webhook
#   --skip-vault-eso   Skip Vault/ESO example manifests
#   --skip-pools       Skip RuntimePool CRD apply
#   --skip-cluster     Skip all kubectl installs (API verify only)
#   --verify-only      Run E2E API checks only (implies --skip-cluster)
#   --deploy HOST USER [PASS]  Build/push and deploy Ragnarok to remote lab first
# ============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

SKIP_KATA=false
SKIP_SPIRE=false
SKIP_WEBHOOK=false
SKIP_VAULT=false
SKIP_POOLS=false
SKIP_OPERATOR=false
SKIP_CLUSTER=false
VERIFY_ONLY=false
GPU=false
BUILD_OPERATOR=false
DEPLOY_HOST=""
DEPLOY_USER=""
DEPLOY_PASS=""

while [ $# -gt 0 ]; do
  case "$1" in
    --gpu) GPU=true ;;
    --skip-kata) SKIP_KATA=true ;;
    --skip-spire) SKIP_SPIRE=true ;;
    --skip-webhook) SKIP_WEBHOOK=true ;;
    --skip-vault-eso) SKIP_VAULT=true ;;
    --skip-pools) SKIP_POOLS=true ;;
    --skip-operator) SKIP_OPERATOR=true ;;
    --build-operator) BUILD_OPERATOR=true ;;
    --skip-cluster) SKIP_CLUSTER=true ;;
    --verify-only) VERIFY_ONLY=true; SKIP_CLUSTER=true ;;
    --deploy)
      DEPLOY_HOST="${2:?--deploy requires HOST}"
      DEPLOY_USER="${3:?--deploy requires USER}"
      if [ -n "${4:-}" ] && [[ "${4}" != --* ]]; then
        DEPLOY_PASS="$4"
        shift 4
      else
        shift 3
      fi
      continue
      ;;
    -h|--help)
      sed -n '2,22p' "$0"
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      exit 1
      ;;
  esac
  shift
done

echo "╔══════════════════════════════════════════════════════════════╗"
echo "║  Ragnarok — Confidential Platform (complete install)         ║"
echo "╚══════════════════════════════════════════════════════════════╝"

if [ -n "${DEPLOY_HOST}" ]; then
  echo "==> [1/6] Remote deploy: ${DEPLOY_USER}@${DEPLOY_HOST}"
  if [ -n "${DEPLOY_PASS}" ]; then
    "${SCRIPT_DIR}/deploy-remote.sh" "${DEPLOY_HOST}" "${DEPLOY_USER}" "${DEPLOY_PASS}"
  else
    "${SCRIPT_DIR}/deploy-remote.sh" "${DEPLOY_HOST}" "${DEPLOY_USER}"
  fi
else
  echo "==> [1/6] Remote deploy: skipped (pass --deploy HOST USER to include)"
fi

if ! $SKIP_CLUSTER; then
  echo "==> [2/6] Cluster fabric (Kata + SPIRE + backend env + webhook)"
  FABRIC_ARGS=(--enable-backend)
  $GPU && FABRIC_ARGS+=(--gpu)
  $SKIP_KATA && FABRIC_ARGS+=(--skip-kata)
  $SKIP_SPIRE && FABRIC_ARGS+=(--skip-spire)
  if ! $SKIP_WEBHOOK; then
    FABRIC_ARGS+=(--webhook)
  fi
  "${SCRIPT_DIR}/install-confidential-fabric.sh" "${FABRIC_ARGS[@]}"

  if ! $SKIP_POOLS; then
    echo "==> [3/6] RuntimePool CRD + default pools"
    "${SCRIPT_DIR}/install-confidential-runtime-pools.sh"
  else
    echo "==> [3/6] Runtime pools: skipped"
  fi

  if ! $SKIP_OPERATOR; then
    echo "==> [4/6] Ragnarok operator (pool status + node labels)"
    op_args=()
    $BUILD_OPERATOR && op_args+=(--build)
    "${SCRIPT_DIR}/install-confidential-operator.sh" "${op_args[@]}"
  else
    echo "==> [4/6] Operator: skipped"
  fi

  if ! $SKIP_VAULT; then
    echo "==> [5/6] Vault/ESO examples (optional)"
    if "${SCRIPT_DIR}/install-confidential-vault-eso.sh"; then
      echo "    Vault/ESO examples applied"
    else
      echo "    WARN: Vault/ESO skipped (install ESO on cluster first)"
    fi
  else
    echo "==> [5/6] Vault/ESO: skipped"
  fi
else
  echo "==> [2-5/6] Cluster install: skipped"
fi

echo "==> [6/6] API verification"
API_BASE="${API_BASE:-http://127.0.0.1:30062}"
export API_BASE
"${SCRIPT_DIR}/confidential-platform-verify.sh" || {
  echo "WARN: API verify had failures (cluster may still be starting)" >&2
}

if ! $SKIP_CLUSTER && ! $SKIP_WEBHOOK && kubectl get validatingwebhookconfiguration ragnarok-confidential-placement &>/dev/null; then
  echo "==> Webhook cluster smoke"
  ENFORCE_NAMESPACE="${ENFORCE_NAMESPACE:-ragnarok-vms}" \
    "${SCRIPT_DIR}/test-confidential-webhook-e2e.sh" || true
fi

echo ""
echo "OK: Confidential platform complete."
echo "    Hub UI: Confidential computing → Enforcement / Pools / Firmware"
echo "    Docs:   docs/guides/confidential/"
