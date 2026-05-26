#!/usr/bin/env bash
# Convenience wrapper — branded banner + colored deploy-all-remote driver.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=scripts/lib/deploy-ui.sh
source "${SCRIPT_DIR}/lib/deploy-ui.sh"

deploy_ui_init

HOST="${1:-${DEPLOY_HOST:-}}"
USER="${2:-${DEPLOY_USER:-}}"
PASS="${3:-${DEPLOY_PASS:-}}"

deploy_ui_banner "${HOST}" "${USER}"

if [ $# -eq 0 ]; then
    echo -e "  ${DEPLOY_UI_DIM}Tip:${DEPLOY_UI_RESET} ${DEPLOY_UI_WHITE}./scripts/deploy-remote.sh <host> <user> [--quick]${DEPLOY_UI_RESET}"
    echo ""
fi

export DEPLOY_UI_ACTIVE=1
exec "${SCRIPT_DIR}/deploy-all-remote.sh" "$@"
