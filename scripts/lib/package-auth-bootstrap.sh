#!/usr/bin/env bash
# Customer install: seeds a random admin login/API key per product on first
# install (never a fixed default) and prints it once so the operator can save it.
# Sourced from package-ui.sh (bundled as .package-lib/package-auth-bootstrap.sh).
set -euo pipefail

# Generate a random password/API-key value. Mirrors pkg_env_ensure_jwt_secret's
# openssl-with-/dev/urandom-fallback pattern so it works even without openssl.
pkg_gen_password() {
    local pw
    pw=$(openssl rand -base64 24 2>/dev/null | tr -dc 'A-Za-z0-9' | cut -c1-24)
    if [[ -z "${pw}" || "${#pw}" -lt 20 ]]; then
        pw=$(head -c 64 /dev/urandom | od -An -tx1 | tr -d ' \n' | cut -c1-24)
    fi
    printf '%s' "${pw}"
}

pkg_env_set_var() {
    local env_file="$1" key="$2" value="$3"
    local tmp
    tmp=$(mktemp)
    if [[ -f "${env_file}" ]]; then
        grep -v "^${key}=" "${env_file}" > "${tmp}" 2>/dev/null || true
    else
        : > "${tmp}"
    fi
    echo "${key}=${value}" >> "${tmp}"
    mv "${tmp}" "${env_file}"
}

pkg_env_get_var() {
    local env_file="$1" key="$2"
    local cur
    cur=$(grep "^${key}=" "${env_file}" 2>/dev/null | tail -1 | cut -d= -f2- | tr -d '\r')
    cur="${cur#\"}" cur="${cur%\"}"
    printf '%s' "${cur}"
}

pkg_env_ensure_var() {
    local env_file="$1" key="$2" default_val="$3"
    [[ -f "${env_file}" ]] || touch "${env_file}"
    if grep -q "^${key}=" "${env_file}" 2>/dev/null; then
        local cur
        cur=$(grep "^${key}=" "${env_file}" | tail -1 | cut -d= -f2- | tr -d '\r')
        cur="${cur#\"}" cur="${cur%\"}"
        [[ -n "${cur}" && "${cur}" != "/path/to/"* && "${cur}" != "change-me"* && "${cur}" != "your-"* ]] && return 0
    fi
    pkg_env_set_var "${env_file}" "${key}" "${default_val}"
}

pkg_env_ensure_jwt_secret() {
    local env_file="$1" var="${2:-JWT_SECRET}"
    local js len
    js=""
    if grep -q "^${var}=" "${env_file}" 2>/dev/null; then
        js=$(grep "^${var}=" "${env_file}" | tail -1 | cut -d= -f2- | tr -d '\r')
        js="${js#\"}" js="${js%\"}"
    fi
    len=${#js}
    if [[ "${len}" -lt 32 ]]; then
        js=$(openssl rand -hex 32 2>/dev/null || head -c 64 /dev/urandom | od -An -tx1 | tr -d ' \n')
        pkg_env_set_var "${env_file}" "${var}" "${js}"
        pkg_ok "${var} written to ${env_file}"
    fi
}

pkg_ragnarok_admin_hash() {
    local pw="${PW:?pkg_ragnarok_admin_hash requires PW to be set}"
    if command -v htpasswd >/dev/null 2>&1; then
        htpasswd -nbBC 12 '' "${pw}" 2>/dev/null | cut -d: -f2-
        return 0
    fi
    if command -v python3 >/dev/null 2>&1; then
        PW="${pw}" python3 - <<'PY' 2>/dev/null || true
import os, sys
pw = os.environ["PW"].encode()
try:
    import bcrypt
    print(bcrypt.hashpw(pw, bcrypt.gensalt(rounds=12)).decode())
except Exception:
    sys.exit(1)
PY
        return 0
    fi
    return 1
}

# Set API key / password / JWT per product env file (random per install, printed once).
pkg_env_bootstrap_auth_for_file() {
    local env_file="$1"
    local root="${PKG_INSTALL_ROOT:-.}"
    local base="${env_file##*/}"
    base="${base%.env}"

    [[ -f "${env_file}" ]] || touch "${env_file}"

    # Freshly generated only if this key/file has no existing real value yet —
    # pkg_env_ensure_var leaves an already-seeded value untouched, so always
    # read back the actual persisted value before displaying it (never assume
    # the value we generated here is the one that ended up on disk).
    local pw
    pw=$(pkg_gen_password)

    case "${base}" in
        packetwolf)
            pkg_env_ensure_var "${env_file}" "PACKETWOLF_HOST" "0.0.0.0"
            pkg_env_ensure_var "${env_file}" "PACKETWOLF_PORT" "9191"
            pkg_env_ensure_var "${env_file}" "PACKETWOLF_ADMIN_API_KEY" "${pw}"
            pkg_env_ensure_var "${env_file}" "PACKETWOLF_ADMIN_PASSWORD" "${pw}"
            pkg_env_ensure_jwt_secret "${env_file}" "JWT_SECRET"
            pkg_env_ensure_var "${env_file}" "UI_DIST_DIR" "${root}/ui"
            local actual
            actual=$(pkg_env_get_var "${env_file}" "PACKETWOLF_ADMIN_PASSWORD")
            pkg_ok "Web login: username admin · password ${actual} (API key ${actual}) — save this now, it is not shown again"
            ;;
        vmrogue)
            pkg_env_ensure_var "${env_file}" "VMROGUE_API_KEY" "${pw}"
            pkg_ok "API key: $(pkg_env_get_var "${env_file}" "VMROGUE_API_KEY") — save this now, it is not shown again"
            ;;
        forge)
            pkg_env_ensure_var "${env_file}" "FORGE_API_KEY" "${pw}"
            pkg_env_ensure_var "${env_file}" "FORGE_API_USER" "admin"
            pkg_ok "API key: $(pkg_env_get_var "${env_file}" "FORGE_API_KEY") — save this now, it is not shown again"
            ;;
        v9s)
            pkg_env_ensure_var "${env_file}" "V9S_API_KEY" "${pw}"
            pkg_env_ensure_var "${env_file}" "V9S_LOCAL_ADMIN_PASSWORD" "${pw}"
            local actual
            actual=$(pkg_env_get_var "${env_file}" "V9S_LOCAL_ADMIN_PASSWORD")
            pkg_ok "Web login: username admin · password ${actual} (API key $(pkg_env_get_var "${env_file}" "V9S_API_KEY")) — save this now, it is not shown again"
            ;;
        ironwolf)
            pkg_env_ensure_var "${env_file}" "IRONWOLF_API_KEY" "${pw}"
            pkg_ok "API key: $(pkg_env_get_var "${env_file}" "IRONWOLF_API_KEY") — save this now, it is not shown again"
            ;;
        aether)
            pkg_env_ensure_var "${env_file}" "AETHER_API_KEY" "${pw}"
            pkg_ok "API key: $(pkg_env_get_var "${env_file}" "AETHER_API_KEY") — save this now, it is not shown again"
            ;;
        ragnarok)
            pkg_env_ensure_jwt_secret "${env_file}" "JWT_SECRET"
            if grep -q "^RAGNAROK_ADMIN_PASSWORD_HASH=" "${env_file}" 2>/dev/null && \
               [[ -n "$(pkg_env_get_var "${env_file}" "RAGNAROK_ADMIN_PASSWORD_HASH")" ]]; then
                pkg_ok "RAGNAROK_ADMIN_PASSWORD_HASH already set — leaving existing admin credential in place"
                return 0
            fi
            local hash
            hash=$(PW="${pw}" pkg_ragnarok_admin_hash) || hash=""
            if [[ -n "${hash}" ]]; then
                pkg_env_set_var "${env_file}" "RAGNAROK_ADMIN_PASSWORD_HASH" "${hash}"
                pkg_ok "RAGNAROK_ADMIN_PASSWORD_HASH set (login admin / ${pw}) — save this now, it is not shown again"
            else
                pkg_warn "Install htpasswd or python3+bcrypt to seed admin — see backend docs"
            fi
            return 0
            ;;
        hypersdk)
            pkg_env_ensure_var "${env_file}" "HYPERSDK_API_KEY" "${pw}"
            pkg_ok "API key: $(pkg_env_get_var "${env_file}" "HYPERSDK_API_KEY") — save this now, it is not shown again"
            ;;
        hyper2kvm)
            pkg_env_ensure_var "${env_file}" "HYPER2KVM_API_KEY" "${pw}"
            pkg_ok "API key: $(pkg_env_get_var "${env_file}" "HYPER2KVM_API_KEY") — save this now, it is not shown again"
            ;;
        *)
            if [[ -n "${PKG_AUTH_API_KEY_VAR:-}" ]]; then
                pkg_env_ensure_var "${env_file}" "${PKG_AUTH_API_KEY_VAR}" "${pw}"
            fi
            if [[ -n "${PKG_AUTH_PASSWORD_VAR:-}" ]]; then
                pkg_env_ensure_var "${env_file}" "${PKG_AUTH_PASSWORD_VAR}" "${pw}"
            fi
            if [[ -n "${PKG_AUTH_JWT_VAR:-}" ]]; then
                pkg_env_ensure_jwt_secret "${env_file}" "${PKG_AUTH_JWT_VAR}"
            fi
            if [[ -n "${PKG_AUTH_USER_VAR:-}" ]]; then
                pkg_env_ensure_var "${env_file}" "${PKG_AUTH_USER_VAR}" "admin"
            fi
            [[ -n "${PKG_AUTH_API_KEY_VAR:-}${PKG_AUTH_PASSWORD_VAR:-}" ]] || return 0
            local shown=""
            [[ -n "${PKG_AUTH_PASSWORD_VAR:-}" ]] && shown=$(pkg_env_get_var "${env_file}" "${PKG_AUTH_PASSWORD_VAR}")
            [[ -z "${shown}" && -n "${PKG_AUTH_API_KEY_VAR:-}" ]] && shown=$(pkg_env_get_var "${env_file}" "${PKG_AUTH_API_KEY_VAR}")
            pkg_ok "Web login: username admin · password/API key ${shown} — save this now, it is not shown again"
            ;;
    esac
}
