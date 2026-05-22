#!/usr/bin/env bash
set -uo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"
export PKG_INSTALL_ROOT="${ROOT}"
# shellcheck source=/dev/null
[[ -f "${ROOT}/.package-lib/package-ui.sh" ]] && source "${ROOT}/.package-lib/package-ui.sh"

[[ "${1:-}" == "-h" || "${1:-}" == "--help" ]] && {
  pkg_script_help "test-package.sh"
  exit 0
}

pkg_counters_reset
pkg_banner "Ragnarok package test" "API · frontend · optional health"

[[ -x ./ragnarok ]] && pkg_ok "ragnarok binary" || pkg_fail "ragnarok"
[[ -f ./frontend/dist/index.html ]] && pkg_ok "frontend/dist" || pkg_fail "frontend/dist"

if curl -sf http://127.0.0.1:5010/health >/dev/null 2>&1; then
  pkg_ok "health :5010"
else
  pkg_skip "API not listening — start ./ragnarok with ragnarok.env"
fi

pkg_summary "Package test"
[[ "${_PKG_COUNTERS_FAIL}" -eq 0 ]]
