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
if [ -f "${REPO_ROOT}/deploy/confidential/allow-operator-network-policy.yaml" ]; then
  kubectl apply -f "${REPO_ROOT}/deploy/confidential/allow-operator-network-policy.yaml"
fi

if $BUILD_LOCAL; then
  echo "    Building operator image via podman|docker..."
  CTR=$(command -v podman || command -v docker || true)
  [ -n "$CTR" ] || { echo "podman or docker required for --build" >&2; exit 1; }
  $CTR build -t "${OPERATOR_IMAGE}" "${REPO_ROOT}/operator/controller"
  K3S_CTR="$(command -v k3s 2>/dev/null || true)"
  [ -x /usr/local/bin/k3s ] && K3S_CTR=/usr/local/bin/k3s
  if [ -n "$K3S_CTR" ]; then
    $CTR save "${OPERATOR_IMAGE}" -o /tmp/ragnarok-operator-image.tar
    sudo "$K3S_CTR" ctr images import /tmp/ragnarok-operator-image.tar 2>/dev/null || true
    rm -f /tmp/ragnarok-operator-image.tar
  fi
fi

tmp="$(mktemp)"
sed "s|ghcr.io/ssahani/ragnarok-operator:0.4.0|${OPERATOR_IMAGE}|g" \
  "${REPO_ROOT}/operator/config/controller-deployment.yaml" >"${tmp}"
kubectl apply -f "${tmp}"
rm -f "${tmp}"

kubectl rollout status deployment/ragnarok-operator-controller -n "${NAMESPACE}" --timeout=120s 2>/dev/null || true
echo "OK: operator controller deployed (${OPERATOR_IMAGE})"
