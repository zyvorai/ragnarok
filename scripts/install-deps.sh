#!/bin/bash
set -euo pipefail
# ============================================================================
# KubeVM Studio — Install all dependencies
# ============================================================================
# Production-grade installer for Rust, Node.js, kubectl, k3s, KubeVirt,
# and all build/runtime dependencies.
#
# Supports: Fedora, RHEL/CentOS/AlmaLinux/Rocky, Ubuntu/Debian, openSUSE
#
# Usage:
#   sudo ./scripts/install-deps.sh          # install everything
#   sudo ./scripts/install-deps.sh --rust   # install only Rust
#   sudo ./scripts/install-deps.sh --verify # check all tools
#
# Individual components:
#   --rust    --node     --kubectl  --k3s
#   --docker  --kubevirt --helm     --build-deps
#   --verify
#
# Environment:
#   DRY_RUN=true    Preview without installing
#   LOG_FILE=path   Custom log path
# ============================================================================

trap 'echo -e "\n[FATAL] install-deps failed at line $LINENO"; exit 1' ERR

# ── Config ──
DRY_RUN="${DRY_RUN:-false}"
LOG_FILE="${LOG_FILE:-/var/log/kubevm-studio-install.log}"
START_TIME=$(date +%s)

# Rust version (minimum)
RUST_MIN="1.75"
NODE_MIN="18"

# ── Helpers ──
info()  { echo "  ✅ $*"; }
warn()  { echo "  ⚠️  $*"; }
error() { echo "  ❌ $*"; }
step()  { echo "  🔹 $*"; }

run() {
    if [ "$DRY_RUN" = "true" ]; then
        echo "    [dry-run] $*"
    else
        "$@"
    fi
}

retry() {
    local attempts=3 delay=2
    for i in $(seq 1 "$attempts"); do
        "$@" && return 0
        warn "Attempt $i/$attempts failed, retrying in ${delay}s..."
        sleep "$delay"
        delay=$((delay * 2))
    done
    error "Failed after $attempts attempts: $*"
    return 1
}

elapsed() {
    echo "$(($(date +%s) - START_TIME))s"
}

# ── Logging ──
setup_logging() {
    mkdir -p "$(dirname "$LOG_FILE")" 2>/dev/null || LOG_FILE="/tmp/kubevm-studio-install.log"
    exec > >(tee -a "$LOG_FILE") 2>&1
}

# ── Detect distro ──
detect_distro() {
    if [ -f /etc/os-release ]; then
        # shellcheck disable=SC1091
        . /etc/os-release
        DISTRO_ID="${ID}"
        DISTRO_FAMILY="${ID_LIKE:-$ID}"
    else
        error "Cannot detect distribution"
        exit 1
    fi

    case "$DISTRO_ID" in
        fedora)                        PKG_MGR="dnf" ;;
        rhel|centos|rocky|alma|almalinux) PKG_MGR="dnf" ;;
        ubuntu|debian|pop)             PKG_MGR="apt" ;;
        opensuse*|sles)                PKG_MGR="zypper" ;;
        *)
            if echo "$DISTRO_FAMILY" | grep -q "rhel\|fedora"; then
                PKG_MGR="dnf"
            elif echo "$DISTRO_FAMILY" | grep -q "debian"; then
                PKG_MGR="apt"
            elif echo "$DISTRO_FAMILY" | grep -q "suse"; then
                PKG_MGR="zypper"
            else
                error "Unsupported distribution: $DISTRO_ID"
                exit 1
            fi
            ;;
    esac

    info "Detected: ${DISTRO_ID} (${PKG_MGR}) — $(uname -m)"
}

# ── Build dependencies (gcc, openssl-dev, pkg-config, etc.) ──
install_build_deps() {
    step "Installing build dependencies"
    case "$PKG_MGR" in
        dnf)
            run dnf install -y gcc gcc-c++ make pkg-config openssl-devel \
                perl-FindBin perl-File-Compare perl-IPC-Cmd \
                git curl wget unzip tar
            ;;
        apt)
            run apt-get update -qq
            run apt-get install -y -qq build-essential pkg-config libssl-dev \
                git curl wget unzip
            ;;
        zypper)
            run zypper install -y gcc gcc-c++ make pkg-config libopenssl-devel \
                git curl wget unzip
            ;;
    esac
    info "Build dependencies installed"
}

# ── Rust toolchain ──
install_rust() {
    if command -v rustc &>/dev/null && command -v cargo &>/dev/null; then
        local ver
        ver=$(rustc --version | grep -oP '\d+\.\d+')
        info "Rust already installed: $(rustc --version)"
        return
    fi

    step "Installing Rust toolchain"
    if [ "$DRY_RUN" = "true" ]; then
        echo "    [dry-run] curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y"
        return
    fi

    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
    # shellcheck disable=SC1091
    source "$HOME/.cargo/env" 2>/dev/null || true
    export PATH="$HOME/.cargo/bin:$PATH"
    info "Rust installed: $(rustc --version)"
}

# ── Node.js + npm ──
install_node() {
    if command -v node &>/dev/null && command -v npm &>/dev/null; then
        info "Node.js already installed: $(node --version)"
        return
    fi

    step "Installing Node.js ${NODE_MIN}+"
    case "$PKG_MGR" in
        dnf)
            # Try nodesource first, fall back to distro package
            if ! command -v node &>/dev/null; then
                run dnf install -y nodejs npm 2>/dev/null || {
                    retry curl -fsSL "https://rpm.nodesource.com/setup_${NODE_MIN}.x" | bash -
                    run dnf install -y nodejs
                }
            fi
            ;;
        apt)
            retry curl -fsSL "https://deb.nodesource.com/setup_${NODE_MIN}.x" | bash -
            run apt-get install -y -qq nodejs
            ;;
        zypper)
            run zypper install -y nodejs npm
            ;;
    esac
    info "Node.js installed: $(node --version 2>/dev/null || echo 'check PATH')"
}

# ── kubectl ──
install_kubectl() {
    if command -v kubectl &>/dev/null; then
        info "kubectl already installed: $(kubectl version --client --short 2>/dev/null || kubectl version --client 2>/dev/null | head -1)"
        return
    fi

    step "Installing kubectl"
    local arch
    case "$(uname -m)" in
        x86_64)  arch="amd64" ;;
        aarch64) arch="arm64" ;;
        *)       error "Unsupported arch: $(uname -m)"; return 1 ;;
    esac

    local ver
    ver=$(retry curl -fsSL https://dl.k8s.io/release/stable.txt)
    retry curl -fsSL "https://dl.k8s.io/release/${ver}/bin/linux/${arch}/kubectl" -o /usr/local/bin/kubectl
    chmod +x /usr/local/bin/kubectl
    info "kubectl installed: $(kubectl version --client --short 2>/dev/null || echo "$ver")"
}

# ── Helm ──
install_helm() {
    if command -v helm &>/dev/null; then
        info "Helm already installed: $(helm version --short 2>/dev/null)"
        return
    fi

    step "Installing Helm"
    retry curl -fsSL https://raw.githubusercontent.com/helm/helm/main/scripts/get-helm-3 | bash
    info "Helm installed: $(helm version --short 2>/dev/null)"
}

# ── Docker ──
install_docker() {
    if command -v docker &>/dev/null; then
        info "Docker already installed: $(docker --version)"
        return
    fi

    step "Installing Docker"
    case "$PKG_MGR" in
        dnf)
            run dnf install -y dnf-plugins-core 2>/dev/null || true
            # Try podman-docker as alternative
            if ! run dnf install -y docker-ce docker-ce-cli containerd.io 2>/dev/null; then
                run dnf install -y podman podman-docker
            fi
            ;;
        apt)
            retry curl -fsSL https://get.docker.com | sh
            ;;
        zypper)
            run zypper install -y docker
            ;;
    esac
    run systemctl enable --now docker 2>/dev/null || true
    info "Docker installed: $(docker --version 2>/dev/null || echo 'installed')"
}

# ── k3s (lightweight Kubernetes) ──
install_k3s() {
    if command -v k3s &>/dev/null; then
        info "k3s already installed: $(k3s --version 2>/dev/null | head -1)"
        return
    fi

    step "Installing k3s (lightweight Kubernetes)"
    if [ "$DRY_RUN" = "true" ]; then
        echo "    [dry-run] curl -sfL https://get.k3s.io | sh -"
        return
    fi

    retry curl -sfL https://get.k3s.io | INSTALL_K3S_EXEC="--disable=traefik" sh -

    # Wait for k3s to be ready
    step "Waiting for k3s to be ready..."
    local retries=30
    while [ $retries -gt 0 ]; do
        if k3s kubectl get nodes &>/dev/null; then
            break
        fi
        sleep 2
        retries=$((retries - 1))
    done

    # Set up kubeconfig
    mkdir -p "$HOME/.kube"
    cp /etc/rancher/k3s/k3s.yaml "$HOME/.kube/config"
    chmod 600 "$HOME/.kube/config"

    info "k3s installed: $(k3s --version 2>/dev/null | head -1)"
}

# ── KubeVirt ──
install_kubevirt() {
    if kubectl get namespace kubevirt &>/dev/null 2>&1; then
        info "KubeVirt already installed"
        return
    fi

    step "Installing KubeVirt"
    if ! command -v kubectl &>/dev/null; then
        warn "kubectl not found — skipping KubeVirt install"
        return
    fi

    local kv_version
    kv_version=$(retry curl -fsSL https://storage.googleapis.com/kubevirt-prow/release/kubevirt/kubevirt/stable.txt)
    info "KubeVirt version: $kv_version"

    run kubectl apply -f "https://github.com/kubevirt/kubevirt/releases/download/${kv_version}/kubevirt-operator.yaml"

    # For non-hardware-virt environments (cloud VMs, CI)
    if ! grep -qE 'vmx|svm' /proc/cpuinfo 2>/dev/null; then
        step "Enabling software emulation (no hardware virtualization detected)"
        run kubectl apply -f - <<'EOF'
apiVersion: kubevirt.io/v1
kind: KubeVirt
metadata:
  name: kubevirt
  namespace: kubevirt
spec:
  configuration:
    developerConfiguration:
      useEmulation: true
EOF
    else
        run kubectl apply -f "https://github.com/kubevirt/kubevirt/releases/download/${kv_version}/kubevirt-cr.yaml"
    fi

    step "Waiting for KubeVirt to be ready (this may take a few minutes)..."
    kubectl wait --for=condition=Available --timeout=300s \
        -n kubevirt kv/kubevirt 2>/dev/null || warn "KubeVirt not ready yet — check: kubectl -n kubevirt get pods"

    info "KubeVirt installed"
}

# ── virtctl (KubeVirt CLI) ──
install_virtctl() {
    if command -v virtctl &>/dev/null; then
        info "virtctl already installed: $(virtctl version --client 2>/dev/null | head -1)"
        return
    fi

    step "Installing virtctl"
    local arch
    case "$(uname -m)" in
        x86_64)  arch="amd64" ;;
        aarch64) arch="arm64" ;;
        *)       error "Unsupported arch: $(uname -m)"; return 1 ;;
    esac

    local kv_version
    kv_version=$(retry curl -fsSL https://storage.googleapis.com/kubevirt-prow/release/kubevirt/kubevirt/stable.txt)
    retry curl -fsSL "https://github.com/kubevirt/kubevirt/releases/download/${kv_version}/virtctl-${kv_version}-linux-${arch}" -o /usr/local/bin/virtctl
    chmod +x /usr/local/bin/virtctl
    info "virtctl installed"
}

# ── Verify all ──
verify_all() {
    echo ""
    step "Verification"
    local ok=0 fail=0 opt=0

    # Required tools
    for tool in rustc cargo node npm kubectl; do
        if command -v "$tool" &>/dev/null; then
            info "$tool: $(command -v "$tool")"
            ok=$((ok + 1))
        else
            error "$tool: NOT FOUND"
            fail=$((fail + 1))
        fi
    done

    # Optional tools
    for tool in docker helm virtctl k3s htpasswd; do
        if command -v "$tool" &>/dev/null; then
            info "$tool: $(command -v "$tool")"
            ok=$((ok + 1))
        else
            warn "$tool: not installed (optional)"
            opt=$((opt + 1))
        fi
    done

    # Rust version
    if command -v rustc &>/dev/null; then
        info "rustc version: $(rustc --version)"
    fi

    # Node version
    if command -v node &>/dev/null; then
        info "node version: $(node --version)"
    fi

    # Kubernetes cluster
    if kubectl cluster-info &>/dev/null 2>&1; then
        info "Kubernetes cluster: connected"
        ok=$((ok + 1))
    else
        warn "Kubernetes cluster: not connected"
        opt=$((opt + 1))
    fi

    # KubeVirt
    if kubectl get namespace kubevirt &>/dev/null 2>&1; then
        info "KubeVirt: installed"
        ok=$((ok + 1))
    else
        warn "KubeVirt: not installed"
        opt=$((opt + 1))
    fi

    echo ""
    info "$ok components ready, $fail missing, $opt optional skipped ($(elapsed))"
}

# ── Main ──
main() {
    if [ "$(id -u)" -ne 0 ] && [ "${1:-}" != "--verify" ] && [ "${1:-}" != "--rust" ]; then
        error "Run as root: sudo $0 $*"
        exit 1
    fi

    if [ $# -eq 0 ] || [ "${1:-}" = "--all" ]; then
        setup_logging
    fi

    if [ "$DRY_RUN" = "true" ]; then
        warn "DRY RUN — no changes will be made"
    fi

    detect_distro

    if [ $# -eq 0 ] || [ "${1:-}" = "--all" ]; then
        echo ""
        echo "  ╔══════════════════════════════════════════════════╗"
        echo "  ║     KubeVM Studio — Dependency Installer         ║"
        echo "  ╚══════════════════════════════════════════════════╝"
        echo ""
        install_build_deps
        install_rust
        install_node
        install_kubectl
        install_helm
        install_docker
        verify_all
        return
    fi

    for arg in "$@"; do
        case "$arg" in
            --build-deps) install_build_deps ;;
            --rust)       install_rust ;;
            --node)       install_node ;;
            --kubectl)    install_kubectl ;;
            --helm)       install_helm ;;
            --docker)     install_docker ;;
            --k3s)        install_k3s ;;
            --kubevirt)   install_kubevirt ;;
            --virtctl)    install_virtctl ;;
            --verify)     detect_distro; verify_all ;;
            --all)        ;; # handled above
            --help|-h)
                echo "Usage: sudo $0 [--all|--verify|--rust|--node|--kubectl|...]"
                echo ""
                echo "Flags: --build-deps --rust --node --kubectl --helm --docker"
                echo "       --k3s --kubevirt --virtctl --verify"
                echo ""
                echo "Env:   DRY_RUN=true  LOG_FILE=/path/to/log"
                exit 0
                ;;
            *)  error "Unknown option: $arg (try --help)"; exit 1 ;;
        esac
    done
}

main "$@"
