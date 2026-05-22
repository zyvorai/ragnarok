#!/usr/bin/env bash
# Build and push Ragnarok images to GHCR (requires: podman or docker, gh auth login)
set -euo pipefail

REGISTRY="${REGISTRY:-ghcr.io/ssahani}"
TAG="${TAG:-0.2.0}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BUILDER="${BUILDER:-docker}"

echo "Publishing ${REGISTRY}/ragnarok-backend:${TAG} and ragnarok-frontend:${TAG}"

${BUILDER} build -t "${REGISTRY}/ragnarok-backend:${TAG}" "${ROOT}/backend"
${BUILDER} build -t "${REGISTRY}/ragnarok-frontend:${TAG}" "${ROOT}/frontend"

${BUILDER} push "${REGISTRY}/ragnarok-backend:${TAG}"
${BUILDER} push "${REGISTRY}/ragnarok-frontend:${TAG}"

echo "Done. Deploy with:"
echo "  kubectl apply -k k8s/overlays/prod"
echo "  # or: helm upgrade --install ragnarok ./charts/ragnarok --set global.imageRegistry=ghcr.io/ssahani --set backend.image.tag=${TAG}"
