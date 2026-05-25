#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"
export PKG_INSTALL_ROOT="${ROOT}"
# shellcheck source=/dev/null
[[ -f "${ROOT}/.package-lib/package-ui.sh" ]] && source "${ROOT}/.package-lib/package-ui.sh"

pkg_parse_install_args "$@"

_PKG_SESSION_START=${SECONDS}
pkg_install_welcome "Ragnarok"
pkg_banner "Ragnarok" "KubeVirt operations · client bundle"
pkg_step_init 4

pkg_step "System dependencies"
[[ -x ./install-client-deps.sh ]] && { ./install-client-deps.sh || pkg_warn "deps issues"; pkg_step_done; } || { pkg_skip "install-client-deps.sh"; pkg_step_done; }

pkg_step "Configuration, admin login & Kubernetes access"
if [[ -f ragnarok.env.example ]]; then
  pkg_k8s_env_configure ragnarok.env.example ragnarok.env "Ragnarok"
else
  pkg_env_bootstrap ragnarok.env.example ragnarok.env 2>/dev/null || true
  pkg_kubeconfig_configure ragnarok.env "Ragnarok" 2>/dev/null || pkg_kubeconfig_configure ./ragnarok.env "Ragnarok" || true
fi
pkg_step_done

pkg_step "Verify binaries"
[[ -x ./ragnarok ]] && pkg_ok "ragnarok" || { pkg_fail "ragnarok missing"; exit 1; }
[[ -d ./frontend/dist ]] && pkg_ok "frontend/dist" || pkg_warn "frontend/dist missing"
pkg_step_done

pkg_step "Smoke test"
[[ -x ./test-package.sh ]] && ./test-package.sh || pkg_warn "test-package.sh"
pkg_step_done

pkg_install_finish "Ragnarok" http 5010 "" \
  "Start: set -a && source ragnarok.env && set +a && ./ragnarok" \
  "Help: cat HELP.txt · ./install.sh --help" \
  "Kubeconfig: ./install.sh --kubeconfig /path/to/config" \
  "API: $(pkg_access_url http 5010)/health ($(pkg_primary_host_label))"
