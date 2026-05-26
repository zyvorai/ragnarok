#!/usr/bin/env bash
# ============================================================================
# deploy-composite-fabric-remote.sh — Lab/production composite Ragnarok + Aether + Kata
#
# 1. Optional: install Kata (CoCo) + SPIRE via install-confidential-fabric.sh
# 2. Deploy Aether to the remote cluster (sibling repo)
# 3. Link Ragnarok backend AETHER_URL for /confidential hub composite banner
# 4. Optional: enable SPIRE on ragnarok-backend (ENABLE_CONFIDENTIAL_PRODUCTION=1)
#
# Usage:
#   ./scripts/deploy-composite-fabric-remote.sh 212.8.252.194 sus
#   ./scripts/deploy-composite-fabric-remote.sh 212.8.252.194 sus --skip-kata
#   ./scripts/deploy-composite-fabric-remote.sh 212.8.252.194 sus --skip-aether
#
# Environment:
#   AETHER_REPO           Path to Aether clone (default ../aether or ../Aether)
#   INSTALL_CONFIDENTIAL_KATA=0     Skip kata helm step
#   INSTALL_CONFIDENTIAL_SPIRE=0    Skip SPIRE helm step
#   ENABLE_CONFIDENTIAL_PRODUCTION=1  Patch backend SPIRE env + socket mount
# ============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

SKIP_KATA=false
SKIP_SPIRE=false
SKIP_AETHER=false
SKIP_LINK=false
POSITIONAL=()

usage() {
  cat <<'EOF'
Usage: deploy-composite-fabric-remote.sh <host> [user] [options]

Options:
  --skip-kata     Do not run install-confidential-kata on remote
  --skip-spire    Do not run install-confidential-spire on remote
  --skip-aether   Do not deploy Aether
  --skip-link     Do not patch Ragnarok AETHER_URL
EOF
}

for arg in "$@"; do
  case "$arg" in
    --skip-kata) SKIP_KATA=true ;;
    --skip-spire) SKIP_SPIRE=true ;;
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

# ── Confidential fabric (Kata + SPIRE) ──
if { ! $SKIP_KATA && [ "${INSTALL_CONFIDENTIAL_KATA:-1}" != "0" ]; } || \
   { ! $SKIP_SPIRE && [ "${INSTALL_CONFIDENTIAL_SPIRE:-1}" != "0" ]; }; then
  log "Syncing confidential fabric installers to ${HOST}..."
  ${SSH} "mkdir -p ~/.deployment/ragnarok/charts ~/.deployment/ragnarok/deploy/confidential/spire"
  for f in install-confidential-kata.sh install-confidential-spire.sh install-confidential-fabric.sh enable-confidential-production.sh; do
    rsync -az "${REPO_ROOT}/scripts/${f}" "${USER}@${HOST}:~/.deployment/ragnarok/"
  done
  rsync -az "${REPO_ROOT}/charts/zyvor-confidential-kata/" "${USER}@${HOST}:~/.deployment/ragnarok/charts/zyvor-confidential-kata/"
  rsync -az "${REPO_ROOT}/deploy/confidential/" "${USER}@${HOST}:~/.deployment/ragnarok/deploy/confidential/"
  ${SSH} "cd ~/.deployment/ragnarok && chmod +x install-confidential-*.sh enable-confidential-production.sh"
  if ! $SKIP_KATA && [ "${INSTALL_CONFIDENTIAL_KATA:-1}" != "0" ]; then
    log "Installing Kata / CoCo..."
    ${SSH} "cd ~/.deployment/ragnarok && ./install-confidential-kata.sh" \
      || log "WARN: kata install failed — continue if already installed"
  fi
  if ! $SKIP_SPIRE && [ "${INSTALL_CONFIDENTIAL_SPIRE:-1}" != "0" ]; then
    log "Installing SPIRE..."
    ${SSH} "cd ~/.deployment/ragnarok && ./install-confidential-spire.sh" \
      || log "WARN: spire install failed — continue if already installed"
  fi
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

if [ "${ENABLE_CONFIDENTIAL_PRODUCTION:-0}" = "1" ]; then
  log "Enabling SPIRE on ragnarok-backend..."
  rsync -az "${REPO_ROOT}/scripts/enable-confidential-production.sh" "${USER}@${HOST}:~/.deployment/ragnarok/"
  ${SSH} "cd ~/.deployment/ragnarok && chmod +x enable-confidential-production.sh && \
    ./enable-confidential-production.sh --spire --mount-agent-socket" \
    || log "WARN: enable-confidential-production failed"
fi

log "Composite fabric deploy finished."
log "  Ragnarok UI:  http://${HOST}:30061/confidential"
log "  Aether API:   http://${HOST}:${AETHER_NODE_PORT:-30090}/health"
