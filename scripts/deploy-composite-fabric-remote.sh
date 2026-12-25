#!/usr/bin/env bash
# ============================================================================
# deploy-composite-fabric-remote.sh — Lab/production composite Ragnarok + Axiom + Kata
#
# 1. Optional: install Kata (CoCo) + SPIRE via install-confidential-fabric.sh
# 2. Deploy Axiom to the remote cluster (sibling repo)
# 3. Link Ragnarok backend AXIOM_URL for /confidential hub composite banner
# 4. Optional: enable SPIRE on ragnarok-backend (ENABLE_CONFIDENTIAL_PRODUCTION=1)
#
# Usage:
#   ./scripts/deploy-composite-fabric-remote.sh <host> <ssh-user>
#   ./scripts/deploy-composite-fabric-remote.sh <host> <ssh-user> --skip-kata
#   ./scripts/deploy-composite-fabric-remote.sh <host> <ssh-user> --skip-axiom
#
# Environment:
#   AXIOM_REPO           Path to Axiom clone (default ../axiom or ../Axiom)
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
  --skip-axiom   Do not deploy Axiom
  --skip-link     Do not patch Ragnarok AXIOM_URL
EOF
}

for arg in "$@"; do
  case "$arg" in
    --skip-kata) SKIP_KATA=true ;;
    --skip-spire) SKIP_SPIRE=true ;;
    --skip-axiom) SKIP_AETHER=true ;;
    --skip-link) SKIP_LINK=true ;;
    -h|--help) usage; exit 0 ;;
    *) POSITIONAL+=("$arg") ;;
  esac
done

HOST="${POSITIONAL[0]:-}"
USER="${POSITIONAL[1]:-${DEPLOY_USER:?set DEPLOY_USER or pass the SSH user as the second argument}}"

if [ -z "${HOST}" ]; then
  usage >&2
  exit 1
fi

die() { echo "[composite-fabric] ERROR: $*" >&2; exit 1; }

find_axiom_repo() {
  for d in "${AXIOM_REPO:-}" "${REPO_ROOT}/../axiom" "${REPO_ROOT}/../Axiom"; do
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

# ── Axiom ──
if ! $SKIP_AETHER; then
  AXIOM_DIR="$(find_axiom_repo)" || die "Axiom repo not found — set AXIOM_REPO"
  log "Deploying Axiom from ${AXIOM_DIR}..."
  "${AXIOM_DIR}/scripts/deploy-remote.sh" "${HOST}" "${USER}"
fi

# ── Link Ragnarok hub ──
if [ "${SKIP_LINK:-false}" != "true" ]; then
  log "Linking Ragnarok composite env on remote..."
  rsync -az "${REPO_ROOT}/scripts/link-axiom-composite.sh" "${USER}@${HOST}:~/.deployment/ragnarok/"
  ${SSH} "cd ~/.deployment/ragnarok && chmod +x link-axiom-composite.sh && \
    AXIOM_NODE_HOST='${HOST}' AXIOM_NODE_PORT='${AXIOM_NODE_PORT:-30090}' ./link-axiom-composite.sh"
fi

if [ "${ENABLE_CONFIDENTIAL_PRODUCTION:-0}" = "1" ]; then
  log "Enabling SPIRE on ragnarok-backend..."
  rsync -az "${REPO_ROOT}/scripts/enable-confidential-production.sh" "${USER}@${HOST}:~/.deployment/ragnarok/"
  ${SSH} "cd ~/.deployment/ragnarok && chmod +x enable-confidential-production.sh && \
    ./enable-confidential-production.sh --spire" \
    || log "WARN: enable-confidential-production failed"
fi

log "Composite fabric deploy finished."
log "  Ragnarok UI:  http://${HOST}:30061/confidential"
log "  Axiom API:   http://${HOST}:${AXIOM_NODE_PORT:-30090}/health"
