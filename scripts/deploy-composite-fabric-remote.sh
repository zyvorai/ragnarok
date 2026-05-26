#!/usr/bin/env bash
# ============================================================================
# deploy-composite-fabric-remote.sh — Lab/production composite Ragnarok + Aether + Kata
#
# 1. Optional: install Confidential Containers + Zyvor RuntimeClasses (Helm)
# 2. Deploy Aether to the remote cluster (sibling repo)
# 3. Link Ragnarok backend AETHER_URL for /confidential hub composite banner
#
# Usage:
#   ./scripts/deploy-composite-fabric-remote.sh 212.8.252.194 sus
#   ./scripts/deploy-composite-fabric-remote.sh 212.8.252.194 sus --skip-kata
#   ./scripts/deploy-composite-fabric-remote.sh 212.8.252.194 sus --skip-aether
#
# Environment:
#   AETHER_REPO           Path to Aether clone (default ../aether or ../Aether)
#   INSTALL_CONFIDENTIAL_KATA=0  Skip kata helm step
# ============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

SKIP_KATA=false
SKIP_AETHER=false
SKIP_LINK=false
POSITIONAL=()

usage() {
  cat <<'EOF'
Usage: deploy-composite-fabric-remote.sh <host> [user] [options]

Options:
  --skip-kata     Do not run install-confidential-kata on remote
  --skip-aether   Do not deploy Aether
  --skip-link     Do not patch Ragnarok AETHER_URL
EOF
}

for arg in "$@"; do
  case "$arg" in
    --skip-kata) SKIP_KATA=true ;;
    --skip-aether) SKIP_AETHER=true ;;
    --skip-link) SKIP_LINK=true ;;
    -h|--help) usage; exit 0 ;;
    *) POSITIONAL+=("$arg") ;;
  esac
done

HOST="${POSITIONAL[0]:-}"
USER="${POSITIONAL[1]:-sus}"

if [ -z "${HOST}" ]; then
  usage >&2
  exit 1
fi

die() { echo "[composite-fabric] ERROR: $*" >&2; exit 1; }

find_aether_repo() {
  for d in "${AETHER_REPO:-}" "${REPO_ROOT}/../aether" "${REPO_ROOT}/../Aether"; do
    [ -n "${d}" ] && [ -f "${d}/scripts/deploy-remote.sh" ] && echo "${d}" && return
  done
  return 1
}

SSH="ssh -o StrictHostKeyChecking=no ${USER}@${HOST}"

log() { echo "[composite-fabric] $*"; }

# ── Kata / CoCo on cluster (kubectl context must be remote) ──
if ! $SKIP_KATA && [ "${INSTALL_CONFIDENTIAL_KATA:-1}" != "0" ]; then
  log "Syncing confidential kata installer to ${HOST}..."
  ${SSH} "mkdir -p ~/.deployment/ragnarok"
  ${SSH} "mkdir -p ~/.deployment/ragnarok/charts ~/.deployment/ragnarok/deploy"
  rsync -az "${REPO_ROOT}/scripts/install-confidential-kata.sh" "${USER}@${HOST}:~/.deployment/ragnarok/"
  rsync -az "${REPO_ROOT}/charts/zyvor-confidential-kata/" "${USER}@${HOST}:~/.deployment/ragnarok/charts/zyvor-confidential-kata/"
  rsync -az "${REPO_ROOT}/deploy/confidential/" "${USER}@${HOST}:~/.deployment/ragnarok/deploy/confidential/"
  log "Running install-confidential-kata on remote (requires helm on cluster admin host)..."
  ${SSH} "cd ~/.deployment/ragnarok && chmod +x install-confidential-kata.sh && ./install-confidential-kata.sh" \
    || log "WARN: confidential kata install failed — continue if CoCo already installed"
fi

# ── Aether ──
if ! $SKIP_AETHER; then
  AETHER_DIR="$(find_aether_repo)" || die "Aether repo not found — set AETHER_REPO"
  log "Deploying Aether from ${AETHER_DIR}..."
  "${AETHER_DIR}/scripts/deploy-remote.sh" "${HOST}" "${USER}"
fi

# ── Link Ragnarok hub ──
if [ "${SKIP_LINK:-false}" != "true" ]; then
  log "Linking Ragnarok composite env on remote..."
  rsync -az "${REPO_ROOT}/scripts/link-aether-composite.sh" "${USER}@${HOST}:~/.deployment/ragnarok/"
  ${SSH} "cd ~/.deployment/ragnarok && chmod +x link-aether-composite.sh && \
    AETHER_NODE_HOST='${HOST}' AETHER_NODE_PORT='${AETHER_NODE_PORT:-30090}' ./link-aether-composite.sh"
fi

log "Composite fabric deploy finished."
log "  Ragnarok UI:  http://${HOST}:30061/confidential"
log "  Aether API:   http://${HOST}:${AETHER_NODE_PORT:-30090}/health"
