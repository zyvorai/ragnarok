#!/usr/bin/env bash
# Ragnarok client runtime dependencies (kubectl + optional full installer).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
if [ -x "${ROOT}/scripts/install-deps.sh" ]; then
  echo "== Ragnarok: install-deps (kubectl, ca-certs) =="
  sudo bash "${ROOT}/scripts/install-deps.sh" --kubectl --build-deps 2>&1 | tail -15 || \
    sudo bash "${ROOT}/scripts/install-deps.sh" --kubectl 2>&1 | tail -10
else
  SUDO=""
  [ "$(id -u)" -ne 0 ] && command -v sudo &>/dev/null && SUDO=sudo
  command -v kubectl &>/dev/null || $SUDO dnf install -y kubectl 2>/dev/null || true
fi
echo "  Cluster: Kubernetes + KubeVirt required"
echo "Done."
