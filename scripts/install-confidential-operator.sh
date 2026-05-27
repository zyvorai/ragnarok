#!/usr/bin/env bash
# Install Ragnarok operator controller (RuntimePool status + node pool labels).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
NAMESPACE="${RAGNAROK_NAMESPACE:-ragnarok}"
OPERATOR_IMAGE="${OPERATOR_IMAGE:-ghcr.io/ssahani/ragnarok-operator:0.4.0}"
BUILD_LOCAL=false

for arg in "$@"; do
  case "$arg" in
    --build) BUILD_LOCAL=true ;;
    -h|--help)
      sed -n '2,12p' "$0"
      exit 0
      ;;
    *) echo "Unknown option: $arg" >&2; exit 1 ;;
  esac
done

echo "==> Ragnarok operator (namespace: ${NAMESPACE})"

kubectl apply -f "${REPO_ROOT}/operator/config/crd.yaml"
kubectl apply -f "${REPO_ROOT}/operator/config/runtime-pool-crd.yaml"
kubectl apply -f "${REPO_ROOT}/operator/config/rbac.yaml"

if $BUILD_LOCAL; then
  echo "    Building operator image via podman|docker..."
  CTR=$(command -v podman || command -v docker || true)
  [ -n "$CTR" ] || { echo "podman or docker required for --build" >&2; exit 1; }
  $CTR build -t "${OPERATOR_IMAGE}" "${REPO_ROOT}/operator/controller"
  if command -v k3s >/dev/null 2>&1; then
    $CTR save "${OPERATOR_IMAGE}" | sudo k3s ctr images import - 2>/dev/null || true
  fi
fi

tmp="$(mktemp)"
sed "s|ghcr.io/ssahani/ragnarok-operator:0.4.0|${OPERATOR_IMAGE}|g" \
  "${REPO_ROOT}/operator/config/controller-deployment.yaml" >"${tmp}"
kubectl apply -f "${tmp}"
rm -f "${tmp}"

kubectl rollout status deployment/ragnarok-operator-controller -n "${NAMESPACE}" --timeout=120s 2>/dev/null || true
echo "OK: operator controller deployed (${OPERATOR_IMAGE})"
