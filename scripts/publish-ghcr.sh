#!/usr/bin/env bash
# Publish Ragnarok Docker images + Helm chart to ghcr.io/zyvorai from the remote build server.
#
# Usage:
#   ZYVORAI_GHCR_TOKEN=<pat> ./scripts/publish-ghcr.sh [host] [user] [version]
#
# Example:
#   ZYVORAI_GHCR_TOKEN=ghp_xxx ./scripts/publish-ghcr.sh <host> <ssh-user> 0.4.0

set -euo pipefail

HOST="${1:-${DEPLOY_HOST:?set DEPLOY_HOST or pass the host as the first argument}}"
RUSER="${2:-${DEPLOY_USER:?set DEPLOY_USER or pass the SSH user as the second argument}}"
VERSION="${3:-0.4.0}"
REMOTE="${RUSER}@${HOST}"
ORG="zyvorai"

# Accept legacy HYPERSDK_GHCR_TOKEN during the org rename transition.
if [[ -z "${ZYVORAI_GHCR_TOKEN:-}" && -n "${HYPERSDK_GHCR_TOKEN:-}" ]]; then
  ZYVORAI_GHCR_TOKEN="${HYPERSDK_GHCR_TOKEN}"
fi

if [[ -z "${ZYVORAI_GHCR_TOKEN:-}" ]]; then
  echo "Error: set ZYVORAI_GHCR_TOKEN before running" >&2
  echo "  export ZYVORAI_GHCR_TOKEN='ghp_...'" >&2
  exit 1
fi

echo "==> Publishing ragnarok v${VERSION} to ghcr.io/${ORG}"

# ── 1. Push Docker images ───────────────────────────────────────────────────
echo "==> [1/2] Pushing Docker images to ghcr.io/${ORG}"
ssh "$REMOTE" bash -s <<ENDSSH
set -euo pipefail
echo "${ZYVORAI_GHCR_TOKEN}" | podman login ghcr.io -u ${ORG} --password-stdin

podman tag docker.io/library/ragnarok-backend:latest ghcr.io/${ORG}/ragnarok:${VERSION}
podman tag docker.io/library/ragnarok-backend:latest ghcr.io/${ORG}/ragnarok:latest
podman push ghcr.io/${ORG}/ragnarok:${VERSION}
podman push ghcr.io/${ORG}/ragnarok:latest

echo "Images pushed: ghcr.io/${ORG}/ragnarok:${VERSION}"
ENDSSH

# ── 2. Push Helm chart ──────────────────────────────────────────────────────
echo "==> [2/2] Packaging and pushing Helm chart to oci://ghcr.io/${ORG}/charts"

CHARTS_DIR="/tmp/ragnarok-charts-${VERSION}"
ssh "$REMOTE" "mkdir -p ${CHARTS_DIR}"
rsync -az --delete charts/ "${REMOTE}:${CHARTS_DIR}/"

ssh "$REMOTE" bash -s <<ENDSSH
set -euo pipefail

if ! command -v helm &>/dev/null; then
  curl -fsSL https://raw.githubusercontent.com/helm/helm/main/scripts/get-helm-3 | bash
fi

echo "${ZYVORAI_GHCR_TOKEN}" | helm registry login ghcr.io -u ${ORG} --password-stdin

# Update chart dependencies
cd ${CHARTS_DIR}/ragnarok && helm dependency update && cd -

mkdir -p /tmp/helm-packages
helm package "${CHARTS_DIR}/ragnarok" -d /tmp/helm-packages

for tgz in /tmp/helm-packages/*.tgz; do
  echo "Pushing \$tgz"
  helm push "\$tgz" oci://ghcr.io/${ORG}/charts
done

rm -rf /tmp/helm-packages ${CHARTS_DIR}
echo "Chart pushed to oci://ghcr.io/${ORG}/charts"
ENDSSH

echo ""
echo "✓ Done. Customer install:"
echo "  helm install ragnarok oci://ghcr.io/${ORG}/charts/ragnarok --version ${VERSION} \\"
echo "    --namespace ragnarok-system --create-namespace"
