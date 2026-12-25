#!/bin/bash
# ============================================================================
# deploy-prod.sh — Deploy to ~/.deployments/ragnarok/
# ============================================================================
# 1. Rsync source to ~/.deployments/ragnarok/
# 2. Build backend + frontend there
# 3. Delete source, keep only: bin/, frontend/dist/, k8s/, migrations/
# 4. Build container images, deploy to k3s
#
# Usage:
#   ./scripts/deploy-prod.sh <host> [user]
#   ./scripts/deploy-prod.sh <host> <ssh-user>
# ============================================================================

set -euo pipefail

info()  { echo "  ✅ $*"; }
error() { echo "  ❌ $*"; exit 1; }
step()  { echo ""; echo "  🔧 $*"; }

HOST="${1:-${DEPLOY_HOST:?set DEPLOY_HOST or pass the host as the first argument}}"
USER="${2:-${DEPLOY_USER:?set DEPLOY_USER or pass the SSH user as the second argument}}"
PASS="${3:-}"

[ -z "$HOST" ] && error "Usage: $0 <host> [user] [ssh_password]"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
DEPLOY_DIR="/home/${USER}/.deployments/ragnarok"

# Admin login password: explicit override via RAGNAROK_ADMIN_PASSWORD, else
# generated fresh for this deploy. Never a fixed/shared default -- a known
# published password on every install this script produces is a real
# admin-takeover risk, not a convenience.
gen_password() {
    if command -v openssl >/dev/null 2>&1; then
        openssl rand -base64 24
    else
        python3 -c "import secrets; print(secrets.token_urlsafe(24))"
    fi
}
ADMIN_PASS="${RAGNAROK_ADMIN_PASSWORD:-$(gen_password)}"

[ -d "$REPO_DIR/backend" ] || error "Not in ragnarok repo"

_ssh() {
    if [ -n "$PASS" ]; then
        SSHPASS="$PASS" sshpass -e ssh -o StrictHostKeyChecking=no "${USER}@${HOST}" "$@"
    else
        ssh -o StrictHostKeyChecking=no "${USER}@${HOST}" "$@"
    fi
}

_rsync() {
    local ssh_cmd="ssh -o StrictHostKeyChecking=no"
    [ -n "$PASS" ] && ssh_cmd="sshpass -e $ssh_cmd"
    SSHPASS="$PASS" rsync -avz --delete \
        --exclude='.git' --exclude='target/' --exclude='node_modules/' \
        --exclude='dist/' --exclude='*.qcow2' --exclude='*.iso' --exclude='.env' \
        -e "$ssh_cmd" "$@"
}

echo ""
echo "  ╔══════════════════════════════════════════════════╗"
echo "  ║     🚀 Ragnarok Production Deploy            ║"
echo "  ╚══════════════════════════════════════════════════╝"
echo ""
echo "  Host:   ${USER}@${HOST}"
echo "  Dir:    ${DEPLOY_DIR}"
echo ""

# ── Step 1: Rsync source to deploy dir ──
step "Step 1: 📤 Syncing source to ${DEPLOY_DIR}"
_ssh "mkdir -p ${DEPLOY_DIR}"
_rsync "$REPO_DIR/" "${USER}@${HOST}:${DEPLOY_DIR}/" 2>&1 | tail -3
info "Source synced"

# ── Step 2: Build backend ──
step "Step 2: 🦀 Building backend"
_ssh "
    source \$HOME/.cargo/env 2>/dev/null || true
    cd ${DEPLOY_DIR}/backend
    cargo build --release 2>&1 | tail -5
    ls -lh target/release/ragnarok
" 2>&1 | tail -5
info "Backend built"

# ── Step 3: Build frontend ──
step "Step 3: 🎨 Building frontend"
_ssh "
    cd ${DEPLOY_DIR}/frontend
    npm ci --prefer-offline 2>&1 | tail -3
    # Use npx for tsc since it may not be in global PATH
    PATH=\"\$PATH:./node_modules/.bin\" npm run build 2>&1 | tail -3
" 2>&1 | tail -5
info "Frontend built"

# ── Step 4: Strip source, keep only artifacts ──
step "Step 4: 🧹 Removing source code, keeping artifacts only"
_ssh "
    # Stage artifacts to temp (use absolute paths)
    rm -rf /tmp/_ragnarok_artifacts
    mkdir -p /tmp/_ragnarok_artifacts
    cp ${DEPLOY_DIR}/backend/target/release/ragnarok /tmp/_ragnarok_artifacts/ragnarok
    cp -r ${DEPLOY_DIR}/frontend/dist /tmp/_ragnarok_artifacts/dist
    cp -r ${DEPLOY_DIR}/k8s /tmp/_ragnarok_artifacts/k8s
    cp -r ${DEPLOY_DIR}/backend/migrations /tmp/_ragnarok_artifacts/migrations

    # Preserve data dir
    cp -r ${DEPLOY_DIR}/data /tmp/_ragnarok_artifacts/data 2>/dev/null || true

    # Nuke everything
    rm -rf ${DEPLOY_DIR}/*
    rm -rf ${DEPLOY_DIR}/.* 2>/dev/null || true

    # Restore artifacts only
    mkdir -p ${DEPLOY_DIR}/bin
    mkdir -p ${DEPLOY_DIR}/frontend
    mkdir -p ${DEPLOY_DIR}/data

    mv /tmp/_ragnarok_artifacts/ragnarok ${DEPLOY_DIR}/bin/ragnarok
    chmod +x ${DEPLOY_DIR}/bin/ragnarok
    mv /tmp/_ragnarok_artifacts/dist ${DEPLOY_DIR}/frontend/dist

    # Write nginx-only Dockerfile (no source needed)
    cat > ${DEPLOY_DIR}/frontend/Dockerfile << 'FDEOF'
FROM nginx:alpine
COPY dist/ /usr/share/nginx/html/
RUN printf 'server {\\n  listen 80;\\n  location / {\\n    root /usr/share/nginx/html;\\n    try_files \$uri \$uri/ /index.html;\\n  }\\n  location /api {\\n    proxy_pass http://ragnarok-backend:5010;\\n  }\\n}\\n' > /etc/nginx/conf.d/default.conf
EXPOSE 80
FDEOF
    mv /tmp/_ragnarok_artifacts/k8s ${DEPLOY_DIR}/k8s
    mv /tmp/_ragnarok_artifacts/migrations ${DEPLOY_DIR}/migrations
    mv /tmp/_ragnarok_artifacts/data ${DEPLOY_DIR}/data 2>/dev/null || true

    rm -rf /tmp/_ragnarok_artifacts

    echo '--- Deployment contents ---'
    ls -la ${DEPLOY_DIR}/
    echo ''
    echo \"Binary:     \$(ls -lh ${DEPLOY_DIR}/bin/ragnarok | awk '{print \$5}')\"
    echo \"Frontend:   \$(find ${DEPLOY_DIR}/frontend/dist -type f | wc -l) files\"
    echo \"K8s:        \$(find ${DEPLOY_DIR}/k8s -type f | wc -l) manifests\"
    echo \"Migrations: \$(find ${DEPLOY_DIR}/migrations -type f | wc -l) files\"

    # Verify no source
    echo ''
    test -f ${DEPLOY_DIR}/backend/Cargo.toml && echo '❌ Backend source found!' || echo '✅ No backend source'
    test -d ${DEPLOY_DIR}/frontend/src && echo '❌ Frontend source found!' || echo '✅ No frontend source'
    test -d ${DEPLOY_DIR}/frontend/node_modules && echo '❌ node_modules found!' || echo '✅ No node_modules'
" 2>&1
info "Source removed, artifacts only"

# ── Step 5: Build container images + deploy ──
step "Step 5: 🐳 Building images + deploying to K8s"
_ssh "
    K3S=\$(which k3s)
    KUBECTL=\$(which kubectl)

    if command -v docker &>/dev/null; then CTR_CMD='docker'
    elif command -v podman &>/dev/null; then CTR_CMD='podman'
    else echo '❌ No container runtime'; exit 1; fi

    # Backend image
    mkdir -p /tmp/ragnarok-img
    cp ${DEPLOY_DIR}/bin/ragnarok /tmp/ragnarok-img/ragnarok-backend
    # Copy virtctl into container if available on host
    cp \$(which virtctl) /tmp/ragnarok-img/virtctl 2>/dev/null || true

    cat > /tmp/ragnarok-img/Dockerfile << 'DEOF'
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
DEOF
    \$CTR_CMD build --net=host -t ragnarok-backend:0.2.0 /tmp/ragnarok-img/ 2>&1 | tail -2
    rm -rf /tmp/ragnarok-img

    # Frontend image
    \$CTR_CMD build --net=host -t ragnarok-frontend:0.2.0 ${DEPLOY_DIR}/frontend/ 2>&1 | tail -2

    # Import into k3s
    \$CTR_CMD save localhost/ragnarok-backend:0.2.0 | sudo \$K3S ctr -n k8s.io images import - 2>&1 | grep -v warning || true
    \$CTR_CMD save localhost/ragnarok-frontend:0.2.0 | sudo \$K3S ctr -n k8s.io images import - 2>&1 | grep -v warning || true
    sudo \$K3S ctr -n k8s.io images tag localhost/ragnarok-backend:0.2.0 docker.io/library/ragnarok-backend:0.2.0 2>/dev/null || true
    sudo \$K3S ctr -n k8s.io images tag localhost/ragnarok-frontend:0.2.0 docker.io/library/ragnarok-frontend:0.2.0 2>/dev/null || true

    # K8s deploy
    \$KUBECTL apply -f ${DEPLOY_DIR}/k8s/base/namespace.yaml
    \$KUBECTL apply -f ${DEPLOY_DIR}/k8s/base/rbac.yaml

    # Admin password generated (or overridden) locally above -- interpolated
    # here as a literal so it never needs to round-trip back out of SSH.
    ADMIN_PASS='${ADMIN_PASS}'

    # Always recreate secret to ensure password matches
    \$KUBECTL delete secret ragnarok-secrets -n ragnarok 2>/dev/null || true
    JWT_SECRET=\$(openssl rand -base64 32)
    if command -v htpasswd &>/dev/null; then
        ADMIN_HASH=\$(htpasswd -nbBC 12 '' \"\$ADMIN_PASS\" | cut -d: -f2)
    else
        pip3 install bcrypt --quiet --break-system-packages 2>/dev/null || true
        ADMIN_HASH=\$(python3 -c \"import bcrypt; print(bcrypt.hashpw(b'\$ADMIN_PASS', bcrypt.gensalt(12)).decode())\")
    fi
    \$KUBECTL create secret generic ragnarok-secrets \
        --from-literal=jwt-secret=\"\$JWT_SECRET\" \
        --from-literal=admin-password-hash=\"\$ADMIN_HASH\" \
        --from-literal=database-url='sqlite:/app/data/ragnarok.db?mode=rwc' \
        -n ragnarok

    \$KUBECTL apply -f ${DEPLOY_DIR}/k8s/base/backend-deployment.yaml
    \$KUBECTL apply -f ${DEPLOY_DIR}/k8s/base/backend-service.yaml
    \$KUBECTL apply -f ${DEPLOY_DIR}/k8s/base/frontend-deployment.yaml
    \$KUBECTL apply -f ${DEPLOY_DIR}/k8s/base/frontend-service.yaml
    \$KUBECTL rollout restart deploy/ragnarok-backend deploy/ragnarok-frontend -n ragnarok

    echo \"Admin: \$ADMIN_PASS\"
" 2>&1
info "Deployed"

# ── Step 6: Verify ──
step "Step 6: ✅ Verifying"
sleep 15
_ssh "
    KUBECTL=\$(which kubectl)
    \$KUBECTL get pods -n ragnarok
    echo ''
    echo \"Frontend: HTTP \$(curl -s -o /dev/null -w '%{http_code}' --connect-timeout 3 http://localhost:30061/)\"
    echo \"Backend:  HTTP \$(curl -s -o /dev/null -w '%{http_code}' --connect-timeout 3 http://localhost:30062/health)\"
" 2>&1

# Save the generated password locally so verify/smoke scripts (and you,
# next week) don't need to re-derive or re-hardcode it.
mkdir -p "$HOME/.ragnarok"
DEPLOY_SECRET_FILE="$HOME/.ragnarok/deploy-${HOST}.env"
(umask 077; printf 'RAGNAROK_ADMIN_PASSWORD=%s\n' "$ADMIN_PASS" > "$DEPLOY_SECRET_FILE")

echo ""
echo "  ════════════════════════════════════════════════════"
echo "  🎉 Deployed: ${USER}@${HOST}"
echo "  ════════════════════════════════════════════════════"
echo ""
echo "  🌐 http://${HOST}:30061"
echo "  🔌 http://${HOST}:30062"
echo "  🔐 admin / ${ADMIN_PASS}"
echo ""
echo "  ⚠️  SAVE THIS PASSWORD NOW — it will not be shown again."
echo "     Also saved to: ${DEPLOY_SECRET_FILE} (mode 600)"
echo ""
echo "  📁 ${DEPLOY_DIR}/"
echo "     bin/ragnarok, frontend/dist/, k8s/, migrations/, data/"
echo "     ✅ No source code"
echo ""
