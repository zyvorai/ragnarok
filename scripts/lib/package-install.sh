#!/usr/bin/env bash
# Ragnarok — one-command client install (extracted tarball).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"
# shellcheck source=/dev/null
[[ -f "${ROOT}/.package-lib/package-ui.sh" ]] && source "${ROOT}/.package-lib/package-ui.sh"

_PKG_SESSION_START=${SECONDS}
pkg_install_welcome "ragnarok"

pkg_banner "Ragnarok client install" "K8s platform API · client bundle"
pkg_step_init 4

pkg_step "System dependencies"
if [[ -x ./install-client-deps.sh ]]; then
  ./install-client-deps.sh && pkg_step_done || { pkg_warn "deps had issues"; pkg_step_done; }
else
  pkg_skip "install-client-deps.sh not found"; pkg_step_done
fi

pkg_step "Configuration"
if [[ -f ragnarok.env.example ]] && [[ ! -f ragnarok.env ]]; then
  cp ragnarok.env.example ragnarok.env
  pkg_ok "Created ragnarok.env"
  pkg_detail "Set KUBECONFIG, DATABASE_URL, JWT_SECRET"
elif [[ -f ragnarok.env ]]; then
  pkg_ok "ragnarok.env present"
else
  pkg_warn "ragnarok.env.example missing"
fi
pkg_step_done

pkg_step "Verify binaries"
if [[ -x ./ragnarok ]] && [[ -f ./frontend/dist/index.html ]]; then
  pkg_ok "ragnarok + frontend/dist"
else
  pkg_fail "ragnarok binary or frontend/dist missing"; exit 1
fi
pkg_step_done

pkg_step "Smoke test"
[[ -x ./test-package.sh ]] && ./test-package.sh || pkg_skip "test-package.sh"
pkg_step_done

pkg_summary "Install complete"
pkg_next_steps \
  "https://zyvor.dev · © @zyvor 2026" \
  "set -a && source ragnarok.env && set +a && ./ragnarok" \
  "API: $(pkg_access_url http 5010)/health ($(pkg_primary_host_label))" \
  "UI: $(pkg_access_url http 3000) (frontend, when running)" \
  "./test-package.sh" \
  "./uninstall.sh --yes [--remove-dir]"
