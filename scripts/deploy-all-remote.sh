#!/usr/bin/env bash
# ============================================================================
# deploy-all-remote.sh — Full Ragnarok K8s deployment to remote host
# ============================================================================
# Mirrors VMRogue/scripts/deploy-all-remote.sh structure:
#   - No default host or user: pass them as arguments or set DEPLOY_HOST and DEPLOY_USER
#   - SUDO="" for root, "sudo" otherwise (same as VMRogue)
#   - Phased logs with durations, remote diagnostics, rsync prefixing
#   - Builder: podman / docker / nerdctl; runtime import: k3s, rke2, microk8s, …
#
# Flow:
#   0. Remote diagnostics (OS, kubectl cluster)
#   1. Rsync repo to ~/.deployment/ragnarok
#   2. Optional bootstrap (--with-deps or --deps-only): install-deps, rustup, node, kubectl
#   3. Build backend + frontend (skipped with --quick)
#   4. Build container images + import into cluster runtime (skipped with --quick)
#   5. kubectl apply manifests (NetworkPolicies + optional Cilium egress like v9s/VMRogue) + rollout restart
#   6. Remove source tree on remote
#   7. Verify NodePorts / health
#
# Usage (same style as VMRogue):
#   ./scripts/deploy-all-remote.sh [host] [user] [--quick]
#   ./scripts/deploy-all-remote.sh [host] [user] [password] [--quick]   # optional sshpass
#
# Extra flags (Ragnarok-specific):
#   --with-deps     Run install-deps + rustup + node + kubectl on remote (needs sudo if not root)
#   --deps-only     Only bootstrap + verify, then exit
#   --build-only    Rsync + compile + npm build, no images / no k8s / no cleanup
#   --uninstall     Remove ragnarok namespace and remote checkout
#   --with-oidc     Patch backend with OIDC env (Keycloak). Requires OIDC_ISSUER / RAGNAROK_OIDC_ISSUER
#                   + client id; pass OIDC_CLIENT_SECRET at deploy time. See contrib/zyvorai-oidc-keycloak.env.example
#
# Environment:
#   DEPLOY_HOST, DEPLOY_USER, DEPLOY_PASS, DEPLOY_DIR (relative under remote $HOME, default .deployment/ragnarok)
#   SKIP_NETWORK_POLICIES=true  — skip k8s/base/network-policies.yaml (emergency only; breaks least-privilege).
#                                 Must be set on the machine running this script (exported env), not only on the SSH host.
#   APPLY_KUBEVIRT_EXTRAS=false — skip k8s/extras/* (allow-all NP + optional Cilium CNP for ragnarok-vms). Default: apply.
#   RAGNAROK_SKIP_CILIUM_EGRESS_BOOTSTRAP=1 — skip k8s/base/bootstrap/cilium-ragnarok-egress.yaml (Cilium API egress)
#   USE_GHCR_IMAGES=1 — skip compile/image build; pull ghcr.io/zyvorai/ragnarok-{backend,frontend}:${GHCR_TAG:-0.2.0}
#   ENABLE_GRPC=0     — leave RAGNAROK_GRPC_ENABLED=0 (default manifest); verify-features gRPC check will fail
#   ENABLE_GRPC=1     — default; set RAGNAROK_GRPC_ENABLED=1 on backend after apply (grpc Service manifest)
#   GHCR_TAG, GHCR_REGISTRY — image tag/registry when USE_GHCR_IMAGES=1 (see docs/PRODUCTION_GHCR_POSTGRES.md)
#   RAGNAROK_ADMIN_PASSWORD — local break-glass password (default: random). Never commit it.
#   RAGNAROK_DEPLOY_WITH_OIDC=1 — same as --with-oidc
#   OIDC_* / RAGNAROK_OIDC_* — issuer, client id/secret, redirect URI, admin/developer groups
# ============================================================================

set -euo pipefail

SCRIPT_DIR_EARLY="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=scripts/lib/deploy-ui.sh
source "${SCRIPT_DIR_EARLY}/lib/deploy-ui.sh"
deploy_ui_init

timestamp() { date +"%H:%M:%S"; }
now_epoch() { date +%s; }

format_duration() {
    local total="$1"
    local mins=$((total / 60))
    local secs=$((total % 60))
    printf "%02dm %02ds" "${mins}" "${secs}"
}

log_step() {
    if [ "${DEPLOY_UI_ACTIVE:-}" = "1" ]; then
        deploy_ui_log_step "$*"
    else
        echo "[$(timestamp)] $*"
    fi
}

STEP_STARTED_AT=0
STEP_NAME=""
RUN_STARTED_AT="$(now_epoch)"

start_phase() {
    STEP_NAME="$1"
    STEP_STARTED_AT="$(now_epoch)"
    if [ "${DEPLOY_UI_ACTIVE:-}" = "1" ]; then
        deploy_ui_start_phase "${STEP_NAME}"
    else
        log_step "▶ ${STEP_NAME}"
    fi
}

end_phase() {
    local ended_at elapsed dur
    ended_at="$(now_epoch)"
    elapsed=$((ended_at - STEP_STARTED_AT))
    dur="$(format_duration "${elapsed}")"
    if [ "${DEPLOY_UI_ACTIVE:-}" = "1" ]; then
        deploy_ui_end_phase "${dur}" "${STEP_NAME}"
    else
        log_step "✔ ${STEP_NAME} finished in ${dur}"
    fi
}

stream_remote() {
    local label="$1"
    local cmd="$2"
    local prefix="  [${label}] "
    if [ "${DEPLOY_UI_ACTIVE:-}" = "1" ]; then
        case "$label" in
            cargo|rustup) prefix="$(deploy_ui_stream_prefix "$label" "$DEPLOY_UI_MAGENTA")" ;;
            npm)          prefix="$(deploy_ui_stream_prefix "$label" "$DEPLOY_UI_GREEN")" ;;
            img|import)   prefix="$(deploy_ui_stream_prefix "$label" "$DEPLOY_UI_CYAN")" ;;
            k8s)          prefix="$(deploy_ui_stream_prefix "$label" "$DEPLOY_UI_BLUE")" ;;
            verify)       prefix="$(deploy_ui_stream_prefix "$label" "$DEPLOY_UI_YELLOW")" ;;
            *)            prefix="$(deploy_ui_stream_prefix "$label" "$DEPLOY_UI_DIM")" ;;
        esac
    fi
    _ssh "${cmd}" 2>&1 | sed -e "s/^/${prefix}/"
}

info() {
    if [ "${DEPLOY_UI_ACTIVE:-}" = "1" ]; then
        deploy_ui_info "$*"
    else
        echo "  ✅ $*"
    fi
}

warn() {
    if [ "${DEPLOY_UI_ACTIVE:-}" = "1" ]; then
        deploy_ui_warn "$*"
    else
        echo "  ⚠️  $*"
    fi
}

error() {
    if [ "${DEPLOY_UI_ACTIVE:-}" = "1" ]; then
        deploy_ui_error "$*"
    else
        echo "  ❌ $*" >&2
        exit 1
    fi
}

QUICK=false
FAST=false
UNINSTALL_MODE=false
DEPS_ONLY=false
BUILD_ONLY=false
WITH_DEPS=false
DEPLOY_WITH_OIDC=false
POSITIONAL=()
for arg in "$@"; do
    case "$arg" in
        --quick)       QUICK=true ;;
        --fast)        FAST=true ;;
        --uninstall)   UNINSTALL_MODE=true ;;
        --deps-only)   DEPS_ONLY=true ;;
        --build-only)  BUILD_ONLY=true ;;
        --with-deps)   WITH_DEPS=true ;;
        --with-oidc)   DEPLOY_WITH_OIDC=true ;;
        --help|-h)
            echo "Usage: $0 [host] [user] [password] [--quick|--fast|--with-deps|--deps-only|--build-only|--with-oidc|--uninstall]"
            echo ""
            echo "  Set host via DEPLOY_HOST=<ip> or first positional arg; DEPLOY_USER=<user> for user."
            echo "  --quick       Skip compile, image build, and import (redeploy manifests only; same idea as VMRogue)"
            echo "  --fast        Skip bootstrap preflight only; still compile + images (old ragnarok --quick)"
            echo "  --with-deps   Install OS build deps, Node, kubectl (sudo if not root)"
            echo "  --deps-only   Only --with-deps + verify, then exit"
            echo "  --build-only  Rsync + compile + frontend build; no containers / k8s"
            echo "  --with-oidc   Enable Keycloak OIDC env on backend (see contrib/zyvorai-oidc-keycloak.env.example)"
            echo "  --uninstall   Delete ragnarok namespace and remote checkout"
            echo ""
            echo "  First-time host: add --with-deps once (needs cargo, node, kubectl, podman|docker)."
            exit 0
            ;;
        *) POSITIONAL+=("$arg") ;;
    esac
done

if [ "${RAGNAROK_DEPLOY_WITH_OIDC:-}" = "1" ] || [ "${RAGNAROK_DEPLOY_WITH_OIDC:-}" = "true" ]; then
    DEPLOY_WITH_OIDC=true
fi

# Normalize OIDC env (RAGNAROK_OIDC_* preferred; OIDC_* accepted).
OIDC_ISSUER_EFF="${RAGNAROK_OIDC_ISSUER:-${OIDC_ISSUER:-}}"
OIDC_CLIENT_ID_EFF="${RAGNAROK_OIDC_CLIENT_ID:-${OIDC_CLIENT_ID:-}}"
OIDC_CLIENT_SECRET_EFF="${RAGNAROK_OIDC_CLIENT_SECRET:-${OIDC_CLIENT_SECRET:-}}"
OIDC_REDIRECT_URI_EFF="${RAGNAROK_OIDC_REDIRECT_URI:-${OIDC_REDIRECT_URI:-}}"
OIDC_ADMIN_GROUPS_EFF="${RAGNAROK_OIDC_ADMIN_GROUPS:-ragnarok-admins}"
OIDC_DEV_GROUPS_EFF="${RAGNAROK_OIDC_DEVELOPER_GROUPS:-ragnarok-developers}"
# Public authorize URL (browser → IdP). Token/userinfo go via in-cluster hostNetwork proxy.
OIDC_PROXY_SVC="http://ragnarok-oidc-idp-proxy.ragnarok-oidc.svc.cluster.local"
OIDC_PROXY_UPSTREAM=""
OIDC_AUTH_EP=""
OIDC_TOKEN_EP=""
OIDC_USERINFO_EP=""

if $DEPLOY_WITH_OIDC; then
    if [ -z "${OIDC_ISSUER_EFF}" ] || [ -z "${OIDC_CLIENT_ID_EFF}" ]; then
        error "--with-oidc requires RAGNAROK_OIDC_ISSUER/OIDC_ISSUER and RAGNAROK_OIDC_CLIENT_ID/OIDC_CLIENT_ID"
    fi
    if [ -z "${OIDC_REDIRECT_URI_EFF}" ]; then
        OIDC_REDIRECT_URI_EFF="http://${POSITIONAL[0]:-${DEPLOY_HOST:-}}:30061/auth/callback"
        warn "OIDC redirect URI unset — defaulting to ${OIDC_REDIRECT_URI_EFF}"
    fi
    if [ -z "${OIDC_CLIENT_SECRET_EFF}" ]; then
        warn "OIDC_CLIENT_SECRET unset — confidential Keycloak clients will fail token exchange"
    fi
    # Derive Keycloak-style endpoints + proxy upstream from issuer
    # (http://host:port/realms/name → upstream http://host:port).
    eval "$(python3 - <<PY
from urllib.parse import urlparse
issuer = "${OIDC_ISSUER_EFF}".rstrip("/")
u = urlparse(issuer)
upstream = f"{u.scheme}://{u.netloc}"
proxy = "${OIDC_PROXY_SVC}".rstrip("/")
realm_path = issuer[len(upstream):]  # e.g. /realms/ragnarok
print(f"OIDC_PROXY_UPSTREAM={upstream!r}")
print(f"OIDC_AUTH_EP={(issuer + '/protocol/openid-connect/auth')!r}")
print(f"OIDC_TOKEN_EP={(proxy + realm_path + '/protocol/openid-connect/token')!r}")
print(f"OIDC_USERINFO_EP={(proxy + realm_path + '/protocol/openid-connect/userinfo')!r}")
PY
)"
    mkdir -p "${SCRIPT_DIR_EARLY}/../k8s/base"
    OIDC_GEN="${SCRIPT_DIR_EARLY}/../k8s/base/oidc-env.generated.env"
    umask 077
    cat >"${OIDC_GEN}" <<EOF
# Auto-generated by deploy-all-remote.sh — do not commit
OIDC_ISSUER=${OIDC_ISSUER_EFF}
OIDC_CLIENT_ID=${OIDC_CLIENT_ID_EFF}
OIDC_CLIENT_SECRET=${OIDC_CLIENT_SECRET_EFF}
OIDC_REDIRECT_URI=${OIDC_REDIRECT_URI_EFF}
OIDC_AUTHORIZATION_ENDPOINT=${OIDC_AUTH_EP}
OIDC_TOKEN_ENDPOINT=${OIDC_TOKEN_EP}
OIDC_USERINFO_ENDPOINT=${OIDC_USERINFO_EP}
RAGNAROK_OIDC_ADMIN_GROUPS=${OIDC_ADMIN_GROUPS_EFF}
RAGNAROK_OIDC_DEVELOPER_GROUPS=${OIDC_DEV_GROUPS_EFF}
RAGNAROK_OIDC_PROXY_UPSTREAM=${OIDC_PROXY_UPSTREAM}
EOF
    info "Wrote gitignored OIDC env → k8s/base/oidc-env.generated.env (browser auth @ IdP, token/userinfo via in-cluster proxy)"
fi

HOST="${POSITIONAL[0]:-${DEPLOY_HOST:-}}"
USER="${POSITIONAL[1]:-${DEPLOY_USER:?set DEPLOY_USER or pass the SSH user as the second argument}}"
PASS="${POSITIONAL[2]:-${DEPLOY_PASS:-}}"
# DEPLOY_DIR env is relative to remote $HOME (same convention as VMRogue .deployment/vmrogue)
REMOTE_RELDIR="${DEPLOY_DIR:-.deployment/ragnarok}"

SCRIPT_DIR="${SCRIPT_DIR_EARLY}"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
REMOTE="${USER}@${HOST}"
# shellcheck source=scripts/lib/remote-ssh.sh
source "${SCRIPT_DIR}/lib/remote-ssh.sh"
remote_ssh_init

[ -d "$REPO_DIR/backend" ]  || error "Not in ragnarok repo: $REPO_DIR"
[ -d "$REPO_DIR/frontend" ] || error "Not in ragnarok repo: $REPO_DIR"

# Admin login password: explicit override via RAGNAROK_ADMIN_PASSWORD, else
# generated fresh for this deploy. Never a fixed/shared default.
gen_admin_password() {
    if command -v openssl >/dev/null 2>&1; then
        openssl rand -base64 24
    else
        python3 -c "import secrets; print(secrets.token_urlsafe(24))"
    fi
}
ADMIN_PASS="${RAGNAROK_ADMIN_PASSWORD:-$(gen_admin_password)}"

if [ -n "$PASS" ] && ! command -v sshpass &>/dev/null; then
    error "sshpass required for password auth (or omit password for SSH keys)"
fi

_ssh() {
    remote_ssh "${REMOTE}" "$@"
}

_rsync() {
    local ssh_cmd="ssh ${SSH_OPTS[*]}"
    if [ -n "$PASS" ]; then
        ssh_cmd="sshpass -e ${ssh_cmd}"
    fi
    # shellcheck disable=SC2086
    rsync -avz --delete \
        --exclude='.git' \
        --exclude='target/' --exclude='node_modules/' \
        --exclude='dist/' --exclude='build/' \
        --exclude='*.qcow2' --exclude='*.iso' --exclude='*.img' \
        --exclude='.env' \
        --exclude='secrets/' \
        --exclude='**/trial-ed25519-private.pem' \
        --exclude='**/trial-ed25519.pkcs8' \
        -e "$ssh_cmd" \
        "$@"
}

REMOTE_HOME="$(remote_ssh_verify "${REMOTE}")" || exit 1
CHECKOUT_DIR="${REMOTE_HOME}/${REMOTE_RELDIR}"

SUDO=""
[ "$USER" != "root" ] && SUDO="sudo"

# ── Container build tool (VMRogue order: podman, docker, nerdctl) ──
CTR_BUILD=$(_ssh 'if command -v podman >/dev/null 2>&1; then echo podman; elif command -v docker >/dev/null 2>&1; then echo docker; elif command -v nerdctl >/dev/null 2>&1; then echo nerdctl; else echo none; fi' | tr -d '\r')

# ── K8s image import path (same detection pattern as VMRogue) ──
K8S_RUNTIME=$(_ssh env "SUDO=${SUDO:-}" bash -s <<'REMOTE_K8S_RUNTIME'
if [ -x /usr/local/bin/k3s ] || command -v k3s >/dev/null 2>&1; then echo k3s
elif [ -x /usr/local/bin/rke2 ] || command -v rke2 >/dev/null 2>&1; then echo rke2
elif command -v microk8s >/dev/null 2>&1; then echo microk8s
elif command -v kind >/dev/null 2>&1; then echo kind
elif command -v minikube >/dev/null 2>&1; then echo minikube
elif command -v docker >/dev/null 2>&1 && docker info 2>/dev/null | grep -q kubernetes; then echo docker-desktop
elif [ -n "${SUDO}" ] && ${SUDO} ctr version >/dev/null 2>&1; then echo containerd
elif [ -n "${SUDO}" ] && ${SUDO} crictl version >/dev/null 2>&1; then echo cri
else echo generic; fi
REMOTE_K8S_RUNTIME
)
K8S_RUNTIME=$(echo "$K8S_RUNTIME" | tr -d '\r')

CLUSTER_FLAVOR=$(_ssh 'if [ -x /usr/local/bin/k3s ] || command -v k3s >/dev/null 2>&1; then echo k3s; elif [ -x /usr/local/bin/rke2 ] || command -v rke2 >/dev/null 2>&1; then echo rke2; elif command -v kubeadm >/dev/null 2>&1; then echo kubeadm; elif command -v kubectl >/dev/null 2>&1; then echo kubernetes; else echo unknown; fi' | tr -d '\r')

BACKEND_IMAGE="ragnarok-backend:0.2.0"
FRONTEND_IMAGE="ragnarok-frontend:0.2.0"

# ── Uninstall ──
if $UNINSTALL_MODE; then
    echo ""
    if [ "${DEPLOY_UI_ACTIVE:-}" = "1" ]; then
        echo -e "${DEPLOY_UI_RED}${DEPLOY_UI_BOLD}"
        echo "  ╔══════════════════════════════════════════════════╗"
        echo "  ║  🗑️   Ragnarok remote uninstall                  ║"
        echo "  ╚══════════════════════════════════════════════════╝"
        echo -e "${DEPLOY_UI_RESET}"
        echo -e "  ${DEPLOY_UI_MAGENTA}🎯 Target${DEPLOY_UI_RESET}  ${REMOTE}"
    else
        echo "  ╔══════════════════════════════════════════════════╗"
        echo "  ║     Ragnarok remote uninstall                    ║"
        echo "  ╚══════════════════════════════════════════════════╝"
        echo "  Target: ${REMOTE}"
    fi
    start_phase "Removing Kubernetes resources + checkout"
    _ssh "
        ${SUDO} kubectl delete namespace ragnarok 2>/dev/null || true
        ${SUDO} kubectl delete namespace ragnarok-oidc 2>/dev/null || true
        ${SUDO} kubectl delete clusterrole ragnarok 2>/dev/null || true
        ${SUDO} kubectl delete clusterrolebinding ragnarok 2>/dev/null || true
        rm -f /usr/local/bin/ragnarok-backend 2>/dev/null || true
        rm -rf '${CHECKOUT_DIR}'
        echo Done
    " 2>&1 || true
    end_phase
    info "Removed from ${HOST}"
    exit 0
fi

if [ "${DEPLOY_UI_ACTIVE:-}" != "1" ]; then
    deploy_ui_banner "${HOST}" "${USER}"
fi
echo ""
if [ "${DEPLOY_UI_ACTIVE:-}" = "1" ]; then
    deploy_ui_header_lines "${REMOTE}" "${CHECKOUT_DIR}" "${CTR_BUILD}" "${K8S_RUNTIME}" \
        "${CLUSTER_FLAVOR}" "$(timestamp)" "$QUICK" "$FAST" "$([ $WITH_DEPS ] || [ $DEPS_ONLY ] && echo true || echo false)"
else
    echo "  🔥 Ragnarok full K8s deploy (VMRogue-style driver)"
    echo "  📡 Target:    ${REMOTE}"
    echo "  📁 Remote:    ${CHECKOUT_DIR}"
    echo "  🐳 Builder:   ${CTR_BUILD}"
    echo "  ☸️  Import:    ${K8S_RUNTIME}"
    echo "  🧭 Cluster:   ${CLUSTER_FLAVOR}"
    echo "  🕒 Started:   $(timestamp)"
    if $QUICK; then echo "  ⏭️  Mode:      --quick (no compile / no image build / no import)"; fi
    if $FAST; then echo "  ⚡ Mode:      --fast (skip preflight; compile + images)"; fi
    if $WITH_DEPS || $DEPS_ONLY; then echo "  📦 Bootstrap: install-deps enabled"; fi
    echo ""
fi

if [ "$CTR_BUILD" = "none" ] && ! $QUICK && ! $BUILD_ONLY; then
    error "No podman/docker/nerdctl on ${HOST} (install one or use --quick if images already loaded)"
fi

# ── [0/7] Diagnostics ──
start_phase "🩺 [0/7] Remote system and cluster diagnostics"
stream_remote "sysinfo" "set -o pipefail; uname -a; echo ''; cat /etc/os-release 2>/dev/null | sed -n '1,6p'; echo ''; echo \"CPU: \$(nproc 2>/dev/null || echo unknown) cores\"; free -h 2>/dev/null || true; echo ''; df -h / 2>/dev/null || true"
stream_remote "k8s-info" "set -o pipefail; echo \"Cluster flavor: ${CLUSTER_FLAVOR}\"; echo \"Runtime import: ${K8S_RUNTIME}\"; if command -v kubectl >/dev/null 2>&1; then ${SUDO} kubectl version --client --short 2>/dev/null || true; echo ''; ${SUDO} kubectl get nodes -o wide 2>/dev/null || true; else echo 'kubectl not found'; fi"
end_phase

# ── [1/7] Rsync ──
start_phase "📦 [1/7] Syncing source to ${HOST}:${CHECKOUT_DIR}"
_ssh "mkdir -p '${CHECKOUT_DIR}'"
# shellcheck disable=SC2086
_rsync "$REPO_DIR/" "${REMOTE}:${CHECKOUT_DIR}/" 2>&1 | sed -e 's/^/  [rsync] /'
end_phase

# ── GuestKit agent source (optional, best-effort) ──
# The FluxVM/GuestKit guest agent binary baked into the backend image comes from the
# sibling GuestKit checkout, not this repo. If it's present locally (default sibling path,
# override with GUESTKIT_SRC_DIR), sync it over so [4/7] can build+bake the real binary;
# otherwise VM cloud-init's curl for it just no-ops (`|| true`) and the rest of Ragnarok
# deploys normally.
GUESTKIT_SRC_DIR="${GUESTKIT_SRC_DIR:-$(cd "$REPO_DIR/../guestkit" 2>/dev/null && pwd || true)}"
GUESTKIT_REMOTE_DIR="${REMOTE_HOME}/guestkit-agent-src"
if [ -n "$GUESTKIT_SRC_DIR" ] && [ -f "$GUESTKIT_SRC_DIR/Cargo.toml" ] && ! $QUICK; then
    start_phase "📦 [1b/7] Syncing GuestKit agent source to ${HOST}"
    _ssh "mkdir -p '${GUESTKIT_REMOTE_DIR}'"
    # shellcheck disable=SC2086
    _rsync "$GUESTKIT_SRC_DIR/" "${REMOTE}:${GUESTKIT_REMOTE_DIR}/" 2>&1 | sed -e 's/^/  [rsync] /'
    end_phase
else
    log_step "⏭️  [1b/7] Skipping GuestKit agent sync (no local checkout found — set GUESTKIT_SRC_DIR to override)"
fi

# ── Bootstrap deps ──
run_bootstrap() {
    log_step "  Installing build deps / node / kubectl (root or ${SUDO})"
    _ssh "
        set -e
        cd '${CHECKOUT_DIR}'
        if [ \"\$(id -u)\" -eq 0 ]; then
            bash scripts/install-deps.sh --build-deps
        else
            ${SUDO} bash scripts/install-deps.sh --build-deps
        fi
    " 2>&1 | sed -e 's/^/  [deps] /' || return 1
    _ssh "
        set -e
        cd '${CHECKOUT_DIR}'
        if ! command -v rustc &>/dev/null; then
            curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
        fi
        source \"\$HOME/.cargo/env\" 2>/dev/null || true
        if [ \"\$(id -u)\" -eq 0 ]; then
            bash scripts/install-deps.sh --node
            bash scripts/install-deps.sh --kubectl
        else
            ${SUDO} bash scripts/install-deps.sh --node
            ${SUDO} bash scripts/install-deps.sh --kubectl
        fi
    " 2>&1 | sed -e 's/^/  [deps] /' || return 1
}

if $DEPS_ONLY; then
    start_phase "📦 [deps-only] Bootstrap"
    run_bootstrap || error "Bootstrap failed"
    end_phase
    stream_remote "verify" "
        source \"\$HOME/.cargo/env\" 2>/dev/null || true
        echo rustc: \$(rustc --version 2>/dev/null || echo MISSING)
        echo cargo: \$(cargo --version 2>/dev/null || echo MISSING)
        echo node:  \$(node --version 2>/dev/null || echo MISSING)
        echo kubectl: \$(kubectl version --client --short 2>/dev/null || echo MISSING)
    "
    echo ""
    echo "════════════════════════════════════════"
    echo "  Dependencies pass complete: ${REMOTE}"
    echo "════════════════════════════════════════"
    exit 0
fi

if $WITH_DEPS; then
    start_phase "📦 [2/7] Bootstrap (--with-deps)"
    run_bootstrap || error "Bootstrap failed"
    end_phase
elif ! $QUICK && ! $BUILD_ONLY && ! $FAST; then
    start_phase "🔎 [2/7] Toolchain preflight / auto-install"
    if ! _ssh "source \"\$HOME/.cargo/env\" 2>/dev/null || true; command -v cargo >/dev/null && command -v node >/dev/null && command -v npm >/dev/null"; then
        run_bootstrap || warn "Auto-bootstrap had errors — run with --with-deps if the build fails"
    else
        _ssh "source \"\$HOME/.cargo/env\" 2>/dev/null || true; echo \"  cargo: \$(cargo --version)\"; echo \"  node: \$(node --version)\""
    fi
    end_phase
fi

# Optional rustup when using --fast (no strict preflight) — matches legacy quick path
if $FAST && ! $QUICK && ! $BUILD_ONLY; then
    start_phase "🦀 [2b/7] Rust toolchain (if missing)"
    _ssh "
        if ! command -v rustc &>/dev/null; then
            curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
        fi
        source \"\$HOME/.cargo/env\" 2>/dev/null || true
        rustc --version && cargo --version
    " 2>&1 | sed -e 's/^/  [rustup] /' || true
    end_phase
fi

USE_GHCR=false
[ "${USE_GHCR_IMAGES:-}" = "1" ] && USE_GHCR=true
GHCR_TAG="${GHCR_TAG:-0.2.0}"
GHCR_REGISTRY="${GHCR_REGISTRY:-ghcr.io/ssahani}"

# ── [3/7] Compile + frontend ──
if $QUICK; then
    log_step "⏭️  [3/7] Skipping compile and npm build (--quick)"
elif $USE_GHCR; then
    log_step "⏭️  [3/7] Skipping compile (USE_GHCR_IMAGES=1 → ${GHCR_REGISTRY}/ragnarok-*:${GHCR_TAG})"
else
    start_phase "🦀 [3/7] Building backend + frontend"
    # Detached builds + poll: avoids SSH drop during long cargo/npm output streams.
    stream_remote "cargo" "
        set -e
        source \"\$HOME/.cargo/env\" 2>/dev/null || true
        cd '${CHECKOUT_DIR}/backend'
        LOG=/tmp/ragnarok-cargo-build.log
        rm -f \"\$LOG\"
        nohup cargo build --release >\"\$LOG\" 2>&1 &
        CPID=\$!
        for i in \$(seq 1 240); do
          if [ -f target/release/ragnarok ] && ! kill -0 \$CPID 2>/dev/null; then
            tail -12 \"\$LOG\"
            ls -lh target/release/ragnarok
            exit 0
          fi
          if ! kill -0 \$CPID 2>/dev/null; then
            tail -40 \"\$LOG\"
            exit 1
          fi
          sleep 15
        done
        tail -40 \"\$LOG\"
        echo 'cargo build timed out after 60m'
        exit 1
    "
    stream_remote "npm" "
        set -e
        cd '${CHECKOUT_DIR}/frontend'
        LOG=/tmp/ragnarok-npm-build.log
        rm -f \"\$LOG\"
        nohup sh -c 'npm ci --prefer-offline && npm run build' >\"\$LOG\" 2>&1 &
        CPID=\$!
        for i in \$(seq 1 120); do
          if [ -f dist/index.html ] && ! kill -0 \$CPID 2>/dev/null; then
            tail -8 \"\$LOG\"
            echo Frontend OK
            exit 0
          fi
          if ! kill -0 \$CPID 2>/dev/null; then
            tail -40 \"\$LOG\"
            exit 1
          fi
          sleep 15
        done
        tail -40 \"\$LOG\"
        echo 'npm build timed out after 30m'
        exit 1
    "
    end_phase

    if _ssh "[ -f '${GUESTKIT_REMOTE_DIR}/Cargo.toml' ]"; then
        stream_remote "guestkit-agent" "
            set -e
            source \"\$HOME/.cargo/env\" 2>/dev/null || true
            cd '${GUESTKIT_REMOTE_DIR}'
            LOG=/tmp/guestkit-agent-build.log
            rm -f \"\$LOG\"
            nohup cargo build --release --no-default-features --features agent --bin zyvor-guest-agent >\"\$LOG\" 2>&1 &
            CPID=\$!
            for i in \$(seq 1 120); do
              if [ -f target/release/zyvor-guest-agent ] && ! kill -0 \$CPID 2>/dev/null; then
                tail -12 \"\$LOG\"
                ls -lh target/release/zyvor-guest-agent
                exit 0
              fi
              if ! kill -0 \$CPID 2>/dev/null; then
                tail -40 \"\$LOG\"
                echo 'guestkit agent build failed -- deploy continues without it'
                exit 0
              fi
              sleep 15
            done
            tail -40 \"\$LOG\"
            echo 'guestkit agent build timed out after 30m -- deploy continues without it'
        " || warn "GuestKit agent build had errors — deploy continues without the baked-in binary"
    fi
fi

if $BUILD_ONLY; then
    echo ""
    echo "════════════════════════════════════════"
    echo "  Build-only complete: ${REMOTE}"
    echo "  Path: ${CHECKOUT_DIR}"
    echo "  Deploy: $0 ${HOST} ${USER} --quick"
    echo "════════════════════════════════════════"
    exit 0
fi

# ── [4/7] Container images + import ──
if $QUICK; then
    log_step "⏭️  [4/7] Skipping image build/import (--quick)"
elif $USE_GHCR; then
    log_step "⏭️  [4/7] Skipping local image build (USE_GHCR_IMAGES=1; cluster must pull from registry)"
else
    start_phase "🐳 [4/7] Building images and importing into ${K8S_RUNTIME}"
    _ssh "
        set -e
        cd '${CHECKOUT_DIR}'
        if command -v docker &>/dev/null; then CTR=docker
        elif command -v podman &>/dev/null; then CTR=podman
        elif command -v nerdctl &>/dev/null; then CTR=nerdctl
        else echo 'no container CLI'; exit 1; fi
        echo \"Using \$CTR\"

        mkdir -p /tmp/ragnarok-build-backend
        cp '${CHECKOUT_DIR}/backend/target/release/ragnarok' /tmp/ragnarok-build-backend/ragnarok-backend
        VIRTCTL_BIN=\$(command -v virtctl 2>/dev/null || true)
        [ -n \"\$VIRTCTL_BIN\" ] && cp \"\$VIRTCTL_BIN\" /tmp/ragnarok-build-backend/virtctl
        [ -f '${GUESTKIT_REMOTE_DIR}/target/release/zyvor-guest-agent' ] && \
            cp '${GUESTKIT_REMOTE_DIR}/target/release/zyvor-guest-agent' /tmp/ragnarok-build-backend/zyvor-guest-agent
        cat > /tmp/ragnarok-build-backend/Dockerfile <<'IMGEOF'
FROM docker.io/library/ubuntu:24.04
WORKDIR /app
RUN apt-get update && apt-get install -y ca-certificates libssl3 curl && rm -rf /var/lib/apt/lists/*
COPY ragnarok-backend /app/ragnarok-backend
IMGEOF
        if [ -f /tmp/ragnarok-build-backend/virtctl ]; then
            echo 'COPY virtctl /usr/local/bin/virtctl' >> /tmp/ragnarok-build-backend/Dockerfile
            echo 'RUN chmod +x /app/ragnarok-backend /usr/local/bin/virtctl && chown -R ubuntu:ubuntu /app' >> /tmp/ragnarok-build-backend/Dockerfile
        else
            echo '[img] virtctl not found on PATH — building backend image without it' >&2
            echo 'RUN chmod +x /app/ragnarok-backend && chown -R ubuntu:ubuntu /app' >> /tmp/ragnarok-build-backend/Dockerfile
        fi
        if [ -f /tmp/ragnarok-build-backend/zyvor-guest-agent ]; then
            echo 'RUN mkdir -p /opt/ragnarok/bin' >> /tmp/ragnarok-build-backend/Dockerfile
            echo 'COPY zyvor-guest-agent /opt/ragnarok/bin/zyvor-guest-agent' >> /tmp/ragnarok-build-backend/Dockerfile
            echo 'RUN chmod +x /opt/ragnarok/bin/zyvor-guest-agent && chown -R ubuntu:ubuntu /opt/ragnarok' >> /tmp/ragnarok-build-backend/Dockerfile
        else
            echo '[img] zyvor-guest-agent binary not found — building backend image without it' >&2
        fi
        cat >> /tmp/ragnarok-build-backend/Dockerfile <<'IMGEOF2'
USER ubuntu
EXPOSE 5010
CMD [\"/app/ragnarok-backend\"]
IMGEOF2
        \$CTR build --net=host -t ${BACKEND_IMAGE} /tmp/ragnarok-build-backend/ 2>&1 | tail -5
        rm -rf /tmp/ragnarok-build-backend

        \$CTR build --net=host -t ${FRONTEND_IMAGE} '${CHECKOUT_DIR}/frontend/' 2>&1 | tail -5
    " 2>&1 | sed -e 's/^/  [img] /'

    case "${K8S_RUNTIME}" in
        k3s)
            K3S_BIN=$(_ssh "command -v k3s 2>/dev/null || echo /usr/local/bin/k3s" | tr -d '\r')
            _ssh "
                ${CTR_BUILD} save ${BACKEND_IMAGE} | ${SUDO} ${K3S_BIN} ctr -n k8s.io images import -
                ${CTR_BUILD} save ${FRONTEND_IMAGE} | ${SUDO} ${K3S_BIN} ctr -n k8s.io images import -
                ${SUDO} ${K3S_BIN} ctr -n k8s.io images tag localhost/${BACKEND_IMAGE} docker.io/library/${BACKEND_IMAGE} 2>/dev/null || true
                ${SUDO} ${K3S_BIN} ctr -n k8s.io images tag localhost/${FRONTEND_IMAGE} docker.io/library/${FRONTEND_IMAGE} 2>/dev/null || true
            " 2>&1 | sed -e 's/^/  [import] /'
            ;;
        rke2)
            RKE2_BIN=$(_ssh "command -v rke2 2>/dev/null || echo /usr/local/bin/rke2" | tr -d '\r')
            _ssh "
                ${CTR_BUILD} save ${BACKEND_IMAGE} | ${SUDO} ${RKE2_BIN} ctr -n k8s.io images import -
                ${CTR_BUILD} save ${FRONTEND_IMAGE} | ${SUDO} ${RKE2_BIN} ctr -n k8s.io images import -
            " 2>&1 | sed -e 's/^/  [import] /'
            ;;
        microk8s)
            _ssh "
                ${CTR_BUILD} save ${BACKEND_IMAGE} > /tmp/rb.tar
                ${CTR_BUILD} save ${FRONTEND_IMAGE} > /tmp/rf.tar
                microk8s ctr image import /tmp/rb.tar
                microk8s ctr image import /tmp/rf.tar
                rm -f /tmp/rb.tar /tmp/rf.tar
            " 2>&1 | sed -e 's/^/  [import] /'
            ;;
        kind)
            _ssh "
                kind load docker-image ${BACKEND_IMAGE} 2>/dev/null || true
                kind load docker-image ${FRONTEND_IMAGE} 2>/dev/null || true
            " 2>&1 | sed -e 's/^/  [import] /'
            ;;
        minikube)
            _ssh "
                ${CTR_BUILD} save ${BACKEND_IMAGE} > /tmp/rb.tar
                ${CTR_BUILD} save ${FRONTEND_IMAGE} > /tmp/rf.tar
                minikube image load /tmp/rb.tar
                minikube image load /tmp/rf.tar
                rm -f /tmp/rb.tar /tmp/rf.tar
            " 2>&1 | sed -e 's/^/  [import] /'
            ;;
        containerd)
            _ssh "
                ${CTR_BUILD} save ${BACKEND_IMAGE} | ${SUDO} ctr -n k8s.io images import -
                ${CTR_BUILD} save ${FRONTEND_IMAGE} | ${SUDO} ctr -n k8s.io images import -
            " 2>&1 | sed -e 's/^/  [import] /'
            ;;
        docker-desktop)
            warn "docker-desktop: images assumed visible to cluster"
            ;;
        generic|cri)
            warn "Unknown/cri runtime — build finished; import skipped (set cluster import manually)"
            ;;
    esac
    end_phase
fi

# ── [5/7] Kubernetes apply ──
start_phase "🚀 [5/7] Applying manifests"
_ssh "
    set -e
    cd '${CHECKOUT_DIR}'
    ${SUDO} kubectl apply -f k8s/base/namespace.yaml
    ${SUDO} kubectl apply -f k8s/base/rbac.yaml

    if [ \"${SKIP_NETWORK_POLICIES:-}\" = \"true\" ]; then
        echo '[k8s] SKIP_NETWORK_POLICIES=true — skipping NetworkPolicies'
    else
        ${SUDO} kubectl apply -f k8s/base/network-policies.yaml
    fi

    if [ \"${APPLY_KUBEVIRT_EXTRAS:-true}\" != \"false\" ]; then
        echo '[k8s] Applying KubeVirt VM namespace extras (k8s/extras/)...'
        ${SUDO} kubectl apply -f k8s/extras/kubevirt-vms-alltraffic-networkpolicy.yaml
        if ${SUDO} kubectl get crd ciliumnetworkpolicies.cilium.io &>/dev/null; then
            ${SUDO} kubectl apply -f k8s/extras/cilium-cnp-kubevirt-vms.yaml || echo '[k8s] Cilium CNP apply failed (non-fatal)'
        else
            echo '[k8s] No CiliumNetworkPolicy CRD — skipping cilium-cnp-kubevirt-vms.yaml'
        fi
    else
        echo '[k8s] APPLY_KUBEVIRT_EXTRAS=false — skipping k8s/extras'
    fi

    if [ \"${RAGNAROK_SKIP_CILIUM_EGRESS_BOOTSTRAP:-}\" != \"1\" ] && [ \"${RAGNAROK_SKIP_CILIUM_EGRESS_BOOTSTRAP:-}\" != \"true\" ] && ${SUDO} kubectl get crd ciliumnetworkpolicies.cilium.io &>/dev/null && [ -f k8s/base/bootstrap/cilium-ragnarok-egress.yaml ]; then
        echo '[k8s] Applying Cilium egress policies (ragnarok + ragnarok-vms; complements allow-dns-only defaults)...'
        ${SUDO} kubectl apply -f k8s/base/bootstrap/cilium-ragnarok-egress.yaml
    else
        echo '[k8s] Skipping Cilium ragnarok egress bootstrap (RAGNAROK_SKIP_CILIUM_EGRESS_BOOTSTRAP=1, no Cilium CRD, or yaml missing)'
    fi

    echo ''
    echo '[k8s] Networking (Cilium + KubeVirt):'
    echo '    • Standard NetworkPolicies in ragnarok exclude virt-launcher pods (no kubevirt.io/domain on default-deny).'
    echo '    • Run VMs in ragnarok-vms (privileged PSS) — see k8s/base/namespace.yaml — and set backend DEFAULT_NAMESPACE=ragnarok-vms for production.'
    echo '    • Cilium bootstrap (if applied) allows app + ragnarok-vms workloads to reach kube-apiserver when the cluster ships default-egress CNPs.'
    echo '    • For temporary debugging only: SKIP_NETWORK_POLICIES=true on the host running deploy-all-remote.sh.'
    echo '    • KubeVirt extras (k8s/extras): set APPLY_KUBEVIRT_EXTRAS=false on this machine to skip; default is apply.'
    echo ''

    export ADMIN_PASS='${ADMIN_PASS}'
    ${SUDO} kubectl delete secret ragnarok-secrets -n ragnarok 2>/dev/null || true
    JWT_SECRET=\$(openssl rand -base64 32)
    if command -v htpasswd &>/dev/null; then
        ADMIN_HASH=\$(htpasswd -nbBC 12 '' \"\$ADMIN_PASS\" | cut -d: -f2)
    elif python3 -c 'import bcrypt' 2>/dev/null; then
        ADMIN_HASH=\$(python3 -c \"import bcrypt; print(bcrypt.hashpw(b'\$ADMIN_PASS', bcrypt.gensalt(12)).decode())\")
    else
        pip3 install bcrypt --quiet --break-system-packages 2>/dev/null || pip3 install bcrypt --quiet 2>/dev/null || true
        ADMIN_HASH=\$(python3 -c \"import bcrypt; print(bcrypt.hashpw(b'\$ADMIN_PASS', bcrypt.gensalt(12)).decode())\")
    fi
    ${SUDO} kubectl create secret generic ragnarok-secrets \\
        --from-literal=jwt-secret=\"\$JWT_SECRET\" \\
        --from-literal=admin-password-hash=\"\$ADMIN_HASH\" \\
        --from-literal=database-url='sqlite:/app/data/ragnarok.db?mode=rwc' \\
        -n ragnarok

    ${SUDO} kubectl apply -f k8s/base/backend-deployment.yaml
    ${SUDO} kubectl apply -f k8s/base/backend-service.yaml
    if [ -f k8s/base/backend-grpc-service.yaml ]; then
      ${SUDO} kubectl apply -f k8s/base/backend-grpc-service.yaml
    fi
    ${SUDO} kubectl apply -f k8s/base/frontend-deployment.yaml
    ${SUDO} kubectl apply -f k8s/base/frontend-service.yaml
    if [ -f k8s/base/ingress.yaml ]; then
      ${SUDO} kubectl apply -f k8s/base/ingress.yaml 2>/dev/null || echo '  [k8s] Ingress apply skipped (edit host/TLS in k8s/base/ingress.yaml)'
    fi

    if [ \"${DEPLOY_WITH_OIDC:-}\" = \"true\" ] && [ -f k8s/base/oidc-env.generated.env ]; then
      if [ -f scripts/lib/apply-oidc-remote.sh ]; then
        SUDO='${SUDO}' bash scripts/lib/apply-oidc-remote.sh k8s/base/oidc-env.generated.env k8s/base/oidc-idp-proxy.yaml
      else
        echo '[k8s] WARN: scripts/lib/apply-oidc-remote.sh missing'
      fi
    fi
    if [ \"${USE_GHCR_IMAGES:-}\" = \"1\" ]; then
      GHCR_TAG='${GHCR_TAG}'
      GHCR_REGISTRY='${GHCR_REGISTRY}'
      ${SUDO} kubectl set image deployment/ragnarok-backend backend=\${GHCR_REGISTRY}/ragnarok-backend:\${GHCR_TAG} -n ragnarok
      ${SUDO} kubectl set image deployment/ragnarok-frontend frontend=\${GHCR_REGISTRY}/ragnarok-frontend:\${GHCR_TAG} -n ragnarok
      for dep in ragnarok-backend ragnarok-frontend; do
        ${SUDO} kubectl patch deployment \"\$dep\" -n ragnarok --type=json -p='[
          {\"op\":\"replace\",\"path\":\"/spec/template/spec/containers/0/imagePullPolicy\",\"value\":\"Always\"}
        ]' 2>/dev/null || true
      done
      if [ -n \"\${GHCR_IMAGE_PULL_SECRET:-}\" ]; then
        ${SUDO} kubectl patch serviceaccount default -n ragnarok --type=merge -p \"{\\\"imagePullSecrets\\\":[{\\\"name\\\":\\\"\${GHCR_IMAGE_PULL_SECRET}\\\"}]}\" 2>/dev/null || true
        echo \"[k8s] imagePullSecret \${GHCR_IMAGE_PULL_SECRET} patched on default SA\"
      fi
      echo \"[k8s] Images set to \${GHCR_REGISTRY}/ragnarok-*:\${GHCR_TAG} (pullPolicy=Always)\"
    fi
    if [ \"${ENABLE_GRPC:-1}\" != \"0\" ]; then
      ${SUDO} kubectl set env deployment/ragnarok-backend -n ragnarok \\
        RAGNAROK_GRPC_ENABLED=1 RAGNAROK_GRPC_LISTEN=0.0.0.0:50051
      echo '[k8s] gRPC enabled (RAGNAROK_GRPC_ENABLED=1)'
    fi
    ${SUDO} kubectl rollout restart deploy/ragnarok-backend deploy/ragnarok-frontend -n ragnarok 2>/dev/null || true
    echo \"Admin password: \$ADMIN_PASS\"
" 2>&1 | sed -e 's/^/  [k8s] /'
end_phase

# ── [6/7] Cleanup checkout ──
start_phase "🧹 [6/7] Removing remote source checkout"
_ssh "rm -rf '${CHECKOUT_DIR}'" 2>&1 | sed -e 's/^/  [clean] /' || true
end_phase

# ── [7/7] Verify ──
SMOKE_LIB="${SCRIPT_DIR}/lib/remote-api-smoke.sh"
start_phase "🔍 [7/7] Verifying"
_ssh "
    ${SUDO} kubectl rollout status deployment/ragnarok-backend -n ragnarok --timeout=180s
    ${SUDO} kubectl rollout status deployment/ragnarok-frontend -n ragnarok --timeout=180s
    sleep 3
    echo ''
    ${SUDO} kubectl get pods -n ragnarok -o wide 2>/dev/null || true
    echo ''
    ${SUDO} kubectl get svc -n ragnarok 2>/dev/null || true
    echo ''
" 2>&1 | sed -e 's/^/  [verify] /'

if [ -f "$SMOKE_LIB" ]; then
    if ! _ssh "SMOKE_MODE=minimal API_BASE=http://127.0.0.1:30062 UI_BASE=http://127.0.0.1:30061 ADMIN_PASS='${ADMIN_PASS}' bash -s" < "$SMOKE_LIB" 2>&1 | sed -e 's/^/  [verify] /'; then
        error "Remote API smoke failed (see [verify] lines above)"
    fi
else
    warn "Smoke library missing: $SMOKE_LIB — skipping API smoke"
fi
end_phase

# Save the generated password locally so verify/smoke scripts (and you,
# next week) don't need to re-derive or re-hardcode it.
mkdir -p "$HOME/.ragnarok"
DEPLOY_SECRET_FILE="$HOME/.ragnarok/deploy-${HOST}.env"
(umask 077; printf 'RAGNAROK_ADMIN_PASSWORD=%s\n' "$ADMIN_PASS" > "$DEPLOY_SECRET_FILE")

TOTAL_DUR="$(format_duration "$(( $(now_epoch) - RUN_STARTED_AT ))")"
if [ "${DEPLOY_UI_ACTIVE:-}" = "1" ]; then
    deploy_ui_success_box "${TOTAL_DUR}" "${HOST}" "${ADMIN_PASS}"
    echo "  💾 Password also saved to: ${DEPLOY_SECRET_FILE} (mode 600)"
else
    echo ""
    echo "════════════════════════════════════════"
    echo "  ✅ Deployment complete"
    echo "════════════════════════════════════════"
    echo "  ⏱️  Total: ${TOTAL_DUR}"
    echo "  🌐 UI:      http://${HOST}:30061"
    echo "  🔌 API:     http://${HOST}:30062"
    echo "  🔐 Login:   admin / ${ADMIN_PASS}   (SAVE THIS — not shown again)"
    echo "  💾 Saved:   ${DEPLOY_SECRET_FILE} (mode 600)"
    echo "  📊 kubectl: kubectl get pods -n ragnarok"
    echo "  💡 Ingress: kubectl get ingress -n ragnarok  (if configured)"
    echo "  🐳 Images:  build+import on node, or set global.imageRegistry=ghcr.io/ssahani in Helm"
    echo "════════════════════════════════════════"
    echo ""
fi
