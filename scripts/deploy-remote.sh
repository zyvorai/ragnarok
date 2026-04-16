#!/bin/bash
# ============================================================================
# deploy-remote.sh — Full Ragnarok deployment to a remote server
# ============================================================================
# One command to fully set up a remote server:
#   1. Rsync repo to remote
#   2. Install system deps (Rust, Node.js, kubectl)
#   3. Build backend (cargo build --release)
#   4. Build frontend (npm ci && npm run build)
#   5. Build container images (auto-detects docker/podman)
#   6. Deploy to k3s (namespace, RBAC, secrets, services with NodePort)
#   7. Verify everything works
#
# Usage:
#   ./scripts/deploy-remote.sh <host> [user] [password]
#   ./scripts/deploy-remote.sh 185.165.240.5 root mypassword
#   ./scripts/deploy-remote.sh 10.0.0.1 root                   # SSH key auth
#   ./scripts/deploy-remote.sh 10.0.0.1 root pass --quick      # rsync + build + redeploy
#   ./scripts/deploy-remote.sh 10.0.0.1 root pass --uninstall  # remove everything
#   ./scripts/deploy-remote.sh 10.0.0.1 root pass --deps-only  # install deps only
#   ./scripts/deploy-remote.sh 10.0.0.1 root pass --build-only # build only (deps installed)
#
# Environment variables:
#   DEPLOY_HOST=185.165.240.5
#   DEPLOY_USER=root
#   DEPLOY_PASS=mypassword
#   DEPLOY_DIR=.deployment/ragnarok   # relative to remote $HOME
# ============================================================================

set -euo pipefail

info()  { echo "  ✅ $*"; }
warn()  { echo "  ⚠️  $*"; }
error() { echo "  ❌ $*"; exit 1; }
step()  { echo ""; echo "  🔧 $*"; }

# ── Parse args ──
QUICK_MODE=false
UNINSTALL_MODE=false
DEPS_ONLY=false
BUILD_ONLY=false
POSITIONAL=()
for arg in "$@"; do
    case "$arg" in
        --quick)      QUICK_MODE=true ;;
        --uninstall)  UNINSTALL_MODE=true ;;
        --deps-only)  DEPS_ONLY=true ;;
        --build-only) BUILD_ONLY=true ;;
        --help|-h)
            echo "Usage: $0 <host> [user] [password] [--quick|--uninstall|--deps-only|--build-only]"
            echo ""
            echo "  --quick       Skip system deps (rsync + build + redeploy)"
            echo "  --deps-only   Only install dependencies, don't build"
            echo "  --build-only  Only rsync + build (deps already installed)"
            echo "  --uninstall   Remove Ragnarok from remote server"
            echo ""
            echo "Full mode: install deps + build + container images + deploy to k3s"
            exit 0
            ;;
        *)  POSITIONAL+=("$arg") ;;
    esac
done

HOST="${POSITIONAL[0]:-${DEPLOY_HOST:-}}"
USER="${POSITIONAL[1]:-${DEPLOY_USER:-root}}"
PASS="${POSITIONAL[2]:-${DEPLOY_PASS:-}}"
# Relative path under remote user's home — resolved to absolute after SSH connect
REMOTE_RELDIR="${DEPLOY_DIR:-.deployment/ragnarok}"

[ -z "$HOST" ] && error "Usage: $0 <host> [user] [password] [--quick]"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

[ -d "$REPO_DIR/backend" ] || error "Not in ragnarok repo: $REPO_DIR"
[ -d "$REPO_DIR/frontend" ] || error "Not in ragnarok repo: $REPO_DIR"

# ── SSH/rsync wrappers (SSHPASS env var — no password in ps) ──
_ssh() {
    if [ -n "$PASS" ]; then
        SSHPASS="$PASS" sshpass -e ssh -o StrictHostKeyChecking=no "${USER}@${HOST}" "$@"
    else
        ssh -o StrictHostKeyChecking=no "${USER}@${HOST}" "$@"
    fi
}

_rsync() {
    local ssh_cmd="ssh -o StrictHostKeyChecking=no"
    if [ -n "$PASS" ]; then
        ssh_cmd="sshpass -e $ssh_cmd"
    fi
    SSHPASS="$PASS" rsync -avz --delete \
        --exclude='.git' \
        --exclude='target/' --exclude='node_modules/' \
        --exclude='dist/' --exclude='build/' \
        --exclude='*.qcow2' --exclude='*.iso' --exclude='*.img' \
        --exclude='.env' \
        -e "$ssh_cmd" \
        "$@"
}

# ── Preflight ──
if [ -n "$PASS" ] && ! command -v sshpass &>/dev/null; then
    error "sshpass required for password auth. Install: dnf install sshpass / apt install sshpass"
fi

# ── Resolve absolute REMOTE_DIR on the remote host ──
REMOTE_DIR="$(_ssh "echo \$HOME/${REMOTE_RELDIR}" 2>/dev/null)" \
    || error "Cannot resolve remote home directory"
# Ensure ~/.deployment exists
_ssh "mkdir -p ${REMOTE_DIR}" 2>/dev/null

# ── Uninstall mode ──
if $UNINSTALL_MODE; then
    echo ""
    echo "  ╔══════════════════════════════════════════════════╗"
    echo "  ║     🗑️  Ragnarok Remote Uninstall            ║"
    echo "  ╚══════════════════════════════════════════════════╝"
    echo ""
    echo "  Host: ${USER}@${HOST}"
    echo ""

    step "Uninstalling Ragnarok"
    _ssh "
        # Stop and remove k8s resources
        kubectl delete namespace ragnarok 2>/dev/null || true
        kubectl delete clusterrole ragnarok 2>/dev/null || true
        kubectl delete clusterrolebinding ragnarok 2>/dev/null || true

        # Remove binaries
        rm -f /usr/local/bin/ragnarok-backend 2>/dev/null || true

        # Remove repo
        rm -rf ${REMOTE_DIR}

        echo 'Done'
    " 2>&1
    info "Ragnarok removed from ${HOST}"
    exit 0
fi

# ── Banner ──
echo ""
echo "  ╔══════════════════════════════════════════════════╗"
echo "  ║     🚀 Ragnarok Remote Deployment           ║"
echo "  ╚══════════════════════════════════════════════════╝"
echo ""
echo "  Host:     ${USER}@${HOST}"
echo "  Auth:     $([ -n "$PASS" ] && echo "🔑 password" || echo "🔐 SSH key")"
echo "  Local:    $REPO_DIR"
echo "  Remote:   $REMOTE_DIR"
if $QUICK_MODE; then
    echo "  Mode:     ⚡ quick (rsync + build + redeploy)"
elif $DEPS_ONLY; then
    echo "  Mode:     📦 deps-only (install dependencies)"
elif $BUILD_ONLY; then
    echo "  Mode:     🔨 build-only (rsync + build)"
else
    echo "  Mode:     📦 full (deps + build + deploy)"
fi
echo ""

# ── Step 1: Rsync repo ──
step "Step 1: 📤 Syncing repository to ${HOST}"
_rsync "$REPO_DIR/" "${USER}@${HOST}:${REMOTE_DIR}/" 2>&1 | tail -3
info "Synced to ${HOST}:${REMOTE_DIR}"

# ── Step 2: Install dependencies ──
if ! $QUICK_MODE && ! $BUILD_ONLY; then
    step "Step 2: 📦 Installing system dependencies"

    _ssh "
        cd ${REMOTE_DIR}
        bash scripts/install-deps.sh --build-deps 2>&1
    " 2>&1 | grep -E '✅|❌|⚠️|Detected' | head -10
    info "Build dependencies installed"

    step "Step 2b: 🦀 Installing Rust toolchain"
    _ssh "
        cd ${REMOTE_DIR}
        if ! command -v rustc &>/dev/null; then
            curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
        fi
        source \$HOME/.cargo/env 2>/dev/null || true
        rustc --version
        cargo --version
    " 2>&1 | tail -5
    info "Rust toolchain ready"

    step "Step 2c: 📦 Installing Node.js"
    _ssh "
        cd ${REMOTE_DIR}
        bash scripts/install-deps.sh --node 2>&1
    " 2>&1 | grep -E '✅|❌|⚠️|Detected' | head -5
    info "Node.js ready"

    step "Step 2d: Installing kubectl"
    _ssh "
        cd ${REMOTE_DIR}
        bash scripts/install-deps.sh --kubectl 2>&1
    " 2>&1 | grep -E '✅|❌|⚠️' | head -5
    info "kubectl ready"
fi

if $DEPS_ONLY; then
    step "Step 3: ✅ Verifying dependencies"
    _ssh "
        source \$HOME/.cargo/env 2>/dev/null || true
        echo \"  rustc:   \$(rustc --version 2>/dev/null || echo 'NOT FOUND')\"
        echo \"  cargo:   \$(cargo --version 2>/dev/null || echo 'NOT FOUND')\"
        echo \"  node:    \$(node --version 2>/dev/null || echo 'NOT FOUND')\"
        echo \"  npm:     \$(npm --version 2>/dev/null || echo 'NOT FOUND')\"
        echo \"  kubectl: \$(kubectl version --client --short 2>/dev/null || echo 'NOT FOUND')\"
    " 2>&1
    echo ""
    echo "  ════════════════════════════════════════════════════"
    echo "  🎉 Dependencies installed: ${USER}@${HOST}"
    echo "  ════════════════════════════════════════════════════"
    exit 0
fi

# ── Step 3: Build backend ──
step "Step 3: 🦀 Building backend (cargo build --release)"
_ssh "
    source \$HOME/.cargo/env 2>/dev/null || true
    cd ${REMOTE_DIR}/backend
    cargo build --release 2>&1 | tail -5
    ls -lh target/release/ragnarok 2>/dev/null || echo 'Binary not found'
" 2>&1 | tail -5
info "Backend built"

# ── Step 4: Build frontend ──
step "Step 4: 🎨 Building frontend (npm ci && npm run build)"
_ssh "
    cd ${REMOTE_DIR}/frontend
    npm ci --prefer-offline 2>&1 | tail -3
    npm run build 2>&1 | tail -3
    ls -la dist/index.html 2>/dev/null && echo 'Frontend build OK' || echo 'Frontend build FAILED'
" 2>&1 | tail -5
info "Frontend built"

if $BUILD_ONLY; then
    step "✅ Build complete"
    _ssh "
        source \$HOME/.cargo/env 2>/dev/null || true
        echo \"  Backend:  \$(ls -lh ${REMOTE_DIR}/backend/target/release/ragnarok 2>/dev/null | awk '{print \$5}') binary\"
        echo \"  Frontend: \$(ls ${REMOTE_DIR}/frontend/dist/ 2>/dev/null | wc -l) files\"
    " 2>&1
    echo ""
    echo "  ════════════════════════════════════════════════════"
    echo "  🎉 Build complete: ${USER}@${HOST}"
    echo "  ════════════════════════════════════════════════════"
    echo ""
    echo "  🔗 Connect: ssh ${USER}@${HOST}"
    echo "  📁 Code:    ${REMOTE_DIR}"
    echo ""
    echo "  🚀 To deploy: $0 ${HOST} ${USER} --quick"
    echo ""
    exit 0
fi

# ── Step 5: Build container images + Deploy to Kubernetes ──
step "Step 5: 🐳 Building container images and deploying to Kubernetes"
_ssh "
    cd ${REMOTE_DIR}

    # ── Install k3s if not present ──
    if ! command -v k3s &>/dev/null; then
        echo 'Installing k3s...'
        curl -sfL https://get.k3s.io | INSTALL_K3S_EXEC='--disable=traefik' sh -
        mkdir -p \$HOME/.kube
        cp /etc/rancher/k3s/k3s.yaml \$HOME/.kube/config
        chmod 600 \$HOME/.kube/config
        echo 'Waiting for k3s...'
        sleep 10
    fi

    # ── Auto-detect container runtime (docker or podman) ──
    if command -v docker &>/dev/null; then
        CTR_CMD='docker'
    elif command -v podman &>/dev/null; then
        CTR_CMD='podman'
    else
        echo '❌ No container runtime (docker/podman) found'
        exit 1
    fi
    echo \"Container runtime: \$CTR_CMD\"

    # ── Build backend container image from pre-built binary ──
    # Uses the already-compiled release binary instead of compiling inside
    # the container, which avoids CNI/network issues with podman
    echo 'Building backend container image...'
    mkdir -p /tmp/ragnarok-build-backend
    cp ${REMOTE_DIR}/backend/target/release/ragnarok /tmp/ragnarok-build-backend/ragnarok-backend
    cp \$(which virtctl) /tmp/ragnarok-build-backend/virtctl 2>/dev/null || true
    cat > /tmp/ragnarok-build-backend/Dockerfile << 'IMGEOF'
FROM debian:bookworm-slim
WORKDIR /app
RUN apt-get update && apt-get install -y ca-certificates libssl3 curl && rm -rf /var/lib/apt/lists/*
COPY ragnarok-backend /app/ragnarok-backend
COPY virtctl /usr/local/bin/virtctl
RUN chmod +x /app/ragnarok-backend /usr/local/bin/virtctl 2>/dev/null || true && \
    useradd -m -u 1000 ragnarok && chown -R ragnarok:ragnarok /app
USER ragnarok
EXPOSE 5010
CMD [\"/app/ragnarok-backend\"]
IMGEOF
    \$CTR_CMD build --net=host -t ragnarok-backend:0.2.0 /tmp/ragnarok-build-backend/ 2>&1 | tail -3
    rm -rf /tmp/ragnarok-build-backend
    echo 'Backend image ready'

    # ── Build frontend container image ──
    echo 'Building frontend container image...'
    \$CTR_CMD build --net=host -t ragnarok-frontend:0.2.0 ${REMOTE_DIR}/frontend/ 2>&1 | tail -3
    echo 'Frontend image ready'

    # ── Import images into k3s containerd (needs sudo for containerd socket) ──
    echo 'Importing images into k3s containerd...'
    K3S_BIN=\$(which k3s 2>/dev/null || echo /usr/local/bin/k3s)
    \$CTR_CMD save ragnarok-backend:0.2.0 | sudo \$K3S_BIN ctr -n k8s.io images import - 2>&1
    \$CTR_CMD save ragnarok-frontend:0.2.0 | sudo \$K3S_BIN ctr -n k8s.io images import - 2>&1
    # Tag so k8s finds them with default docker.io/library/ prefix
    sudo \$K3S_BIN ctr -n k8s.io images tag localhost/ragnarok-backend:0.2.0 docker.io/library/ragnarok-backend:0.2.0 2>/dev/null || true
    sudo \$K3S_BIN ctr -n k8s.io images tag localhost/ragnarok-frontend:0.2.0 docker.io/library/ragnarok-frontend:0.2.0 2>/dev/null || true
    echo 'Images imported'

    # ── Apply Kubernetes manifests ──
    echo 'Applying Kubernetes manifests...'

    # Namespace
    kubectl apply -f k8s/base/namespace.yaml

    # RBAC (ClusterRole for cross-namespace VM access + metrics API)
    kubectl apply -f k8s/base/rbac.yaml

    # Fixed credentials
    export ADMIN_PASS='Admin@321'
    kubectl delete secret ragnarok-secrets -n ragnarok 2>/dev/null || true
    JWT_SECRET=\$(openssl rand -base64 32)
    if command -v htpasswd &>/dev/null; then
        ADMIN_HASH=\$(htpasswd -nbBC 12 '' \"\$ADMIN_PASS\" | cut -d: -f2)
    elif python3 -c 'import bcrypt' 2>/dev/null; then
        ADMIN_HASH=\$(python3 -c \"import bcrypt; print(bcrypt.hashpw(b'\$ADMIN_PASS', bcrypt.gensalt(12)).decode())\")
    else
        pip3 install bcrypt --quiet --break-system-packages 2>/dev/null || pip3 install bcrypt --quiet 2>/dev/null || true
        ADMIN_HASH=\$(python3 -c \"import bcrypt; print(bcrypt.hashpw(b'\$ADMIN_PASS', bcrypt.gensalt(12)).decode())\")
    fi
    kubectl create secret generic ragnarok-secrets \
        --from-literal=jwt-secret=\"\$JWT_SECRET\" \
        --from-literal=admin-password-hash=\"\$ADMIN_HASH\" \
        --from-literal=database-url='sqlite:/app/data/ragnarok.db?mode=rwc' \
        -n ragnarok

    # Deployments and Services (NodePort on 30061/30062)
    kubectl apply -f k8s/base/backend-deployment.yaml
    kubectl apply -f k8s/base/backend-service.yaml
    kubectl apply -f k8s/base/frontend-deployment.yaml
    kubectl apply -f k8s/base/frontend-service.yaml

    # Force pods to pick up new images
    kubectl rollout restart deploy/ragnarok-backend deploy/ragnarok-frontend -n ragnarok 2>/dev/null || true

    echo \"Admin password: \$ADMIN_PASS\"
    echo 'Manifests applied'
" 2>&1
info "Deployed to Kubernetes"

# ── Step 6: Verify ──
step "Step 6: ✅ Verifying deployment"
_ssh "
    echo ''
    echo '⏳ Waiting for pods to be ready...'
    kubectl wait --for=condition=available --timeout=120s \
        deployment/ragnarok-backend deployment/ragnarok-frontend \
        -n ragnarok 2>/dev/null && echo '  All deployments ready' || echo '  ⚠️ Deployments not ready yet'
    echo ''
    echo '📊 Pod status:'
    kubectl get pods -n ragnarok -o wide 2>/dev/null || echo '  No pods found'
    echo ''
    echo '🔗 Services:'
    kubectl get svc -n ragnarok 2>/dev/null || echo '  No services found'
    echo ''

    # Smoke test
    echo '🩺 Smoke test:'
    FRONTEND_CODE=\$(curl -s -o /dev/null -w '%{http_code}' --connect-timeout 3 http://localhost:30061/ 2>/dev/null || echo '000')
    BACKEND_CODE=\$(curl -s -o /dev/null -w '%{http_code}' --connect-timeout 3 http://localhost:30062/health 2>/dev/null || echo '000')
    echo \"  Frontend: HTTP \$FRONTEND_CODE\"
    echo \"  Backend:  HTTP \$BACKEND_CODE\"
" 2>&1

# ── Step 7: Clean up source from remote ──
step "Step 7: 🧹 Removing source code from remote"
_ssh "
    rm -rf ${REMOTE_DIR}
    echo 'Source removed from remote'
" 2>&1
info "Source cleaned up from ${HOST}"

echo ""
echo "  ════════════════════════════════════════════════════"
echo "  🎉 Deployment complete: ${USER}@${HOST}"
echo "  ════════════════════════════════════════════════════"
echo ""
echo "  🌐 Access the UI:"
echo "    http://${HOST}:30061"
echo ""
echo "  🔌 Backend API:"
echo "    http://${HOST}:30062"
echo ""
echo "  🔐 Login credentials:"
echo "    Username: admin"
echo "    Password: Admin@321"
echo ""
echo "  🔗 SSH access:"
echo "    ssh ${USER}@${HOST}"
echo ""
echo "  📊 Check status:"
echo "    kubectl get pods -n ragnarok"
echo ""
