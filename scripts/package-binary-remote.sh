#!/usr/bin/env bash
# ============================================================================
# package-binary-remote.sh — Build Ragnarok on a remote Linux host and tarball it
# ============================================================================
# Usage:
#   ./scripts/package-binary-remote.sh <host> [user] [--fetch] [--reuse-build] [--skip-deps]
# See: docs/PACKAGE_BINARY_REMOTE.md
# ============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"

FETCH=false
REUSE_BUILD=false
SKIP_DEPS=false
POSITIONAL=()

for arg in "$@"; do
    case "$arg" in
        --fetch) FETCH=true ;;
        --reuse-build) REUSE_BUILD=true ;;
        --skip-deps) SKIP_DEPS=true ;;
        -h|--help)
            sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'
            exit 0
            ;;
        *) POSITIONAL+=("$arg") ;;
    esac
done

HOST="${POSITIONAL[0]:-${DEPLOY_HOST:-}}"
USER="${POSITIONAL[1]:-${DEPLOY_USER:?set DEPLOY_USER or pass the SSH user as the second argument}}"
SSH_TIMEOUT="${DEPLOY_SSH_TIMEOUT:-20}"

[[ -n "${HOST}" ]] || { echo "Usage: $0 <host> [user] [--fetch]" >&2; exit 1; }

VERSION="${RAGNAROK_PACKAGE_VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' "${REPO_DIR}/backend/Cargo.toml" | head -1)}"
VERSION="${VERSION:-0.4.0}"
ARCH="linux-amd64"
REMOTE="${USER}@${HOST}"
REMOTE_HOME=$(ssh -o BatchMode=yes -o ConnectTimeout="${SSH_TIMEOUT}" "${REMOTE}" 'echo "$HOME"')
BUILD_DIR="${REMOTE_HOME}/.deployment/ragnarok-package"
OUT_DIR="${RAGNAROK_PACKAGE_DIR:-${REMOTE_HOME}/ragnarok-dist}"
ARTIFACT="ragnarok-${VERSION}-${ARCH}"
LOCAL_DIST="${REPO_DIR}/dist"

RSYNC_EXCLUDES=(
    --exclude='.git/'
    --exclude='backend/target/'
    --exclude='frontend/node_modules/'
    --exclude='frontend/dist/'
    --exclude='secrets/'
    --exclude='**/trial-ed25519-private.pem'
    --exclude='**/trial-ed25519.pkcs8'
)

# shellcheck source=lib/package-remote-ui.sh
source "${SCRIPT_DIR}/lib/package-remote-ui.sh"

pkg_remote_banner "Ragnarok" "${VERSION}" "${REMOTE}" "${ARCH}"

if [[ "${RAGNAROK_REMOTE_SKIP_SSH_CHECK:-}" != "1" ]]; then
    pkg_remote_phase "Preflight"
    ssh -o BatchMode=yes -o ConnectTimeout="${SSH_TIMEOUT}" -o StrictHostKeyChecking=accept-new "${REMOTE}" "true"
    pkg_ok "SSH ${REMOTE}"
fi

pkg_remote_phase "Sync source"
pkg_remote_kv "Build dir" "${BUILD_DIR}"

# Signed evaluation token for the customer tarball (private key never leaves this machine).
if [[ -f "${REPO_DIR}/secrets/trial-ed25519-private.pem" ]]; then
    python3 "${REPO_DIR}/scripts/trial-tool.py" issue \
        --who "Ragnarok evaluation ${VERSION}" \
        --days 30 \
        -o "${REPO_DIR}/trial.token"
    pkg_ok "Issued trial.token"
else
    echo "warn: secrets/trial-ed25519-private.pem missing — package will not include trial.token" >&2
fi

ssh "${REMOTE}" "mkdir -p '${BUILD_DIR}'"
rsync -az --delete "${RSYNC_EXCLUDES[@]}" \
    -e "ssh -o StrictHostKeyChecking=no -o ServerAliveInterval=15 -o ServerAliveCountMax=120" \
    "${REPO_DIR}/" "${REMOTE}:${BUILD_DIR}/"

if ! $SKIP_DEPS; then
    pkg_remote_phase "Build dependencies"
    ssh "${REMOTE}" bash -s <<REMOTE_DEPS
set -euo pipefail
cd '${BUILD_DIR}'
SUDO=""
[ "\$(id -u)" -ne 0 ] && command -v sudo &>/dev/null && SUDO=sudo
if [ -f scripts/install-deps.sh ]; then
  \$SUDO bash scripts/install-deps.sh --rust --node --build-deps 2>&1 | tail -20
else
  if command -v dnf &>/dev/null; then
    \$SUDO dnf install -y golang gcc git nodejs npm 2>&1 | tail -8
  fi
  if ! command -v cargo &>/dev/null; then
    curl -fsSL https://sh.rustup.rs | sh -s -- -y
  fi
fi
source "\$HOME/.cargo/env" 2>/dev/null || true
command -v cargo && command -v npm
REMOTE_DEPS
fi

BUILD_NEEDED=true
if $REUSE_BUILD; then
    if ssh "${REMOTE}" "test -x '${BUILD_DIR}/backend/target/release/ragnarok' && test -f '${BUILD_DIR}/frontend/dist/index.html'"; then
        BUILD_NEEDED=false
        pkg_ok "Reusing build (--reuse-build)"
    fi
fi

if $BUILD_NEEDED; then
    pkg_remote_phase "Compile"
    pkg_info "Building…"
    ssh "${REMOTE}" bash -s <<REMOTE_BUILD
set -euo pipefail
cd '${BUILD_DIR}'
source "\$HOME/.cargo/env" 2>/dev/null || true
cd backend && cargo build --release
cd ../frontend
if [ -f package-lock.json ]; then npm ci --prefer-offline; else npm install; fi
npm run build
test -f dist/index.html
REMOTE_BUILD
fi

pkg_remote_phase "Assemble customer bundle"
pkg_remote_kv "Output" "${OUT_DIR}/${ARTIFACT}"
ssh "${REMOTE}" bash -s <<REMOTE_PACK
set -euo pipefail
OUT_DIR='${OUT_DIR}'
BUILD_DIR='${BUILD_DIR}'
ARTIFACT='${ARTIFACT}'
VERSION='${VERSION}'

STAGE="\${OUT_DIR}/\${ARTIFACT}"
rm -rf "\${STAGE}"
mkdir -p "\${STAGE}/frontend/dist" "\${STAGE}/scripts"
cp "\${BUILD_DIR}/backend/target/release/ragnarok" "\${STAGE}/ragnarok"
chmod +x "\${STAGE}/ragnarok"
cp -a "\${BUILD_DIR}/frontend/dist/." "\${STAGE}/frontend/dist/"
cp "\${BUILD_DIR}/backend/.env.example" "\${STAGE}/ragnarok.env.example" 2>/dev/null || true
# Trial / licensing guides (Ragnarok is proprietary; FluxVM is free)
cp "\${BUILD_DIR}/docs/AFTER-TRIAL.md" "\${STAGE}/AFTER-TRIAL.md" 2>/dev/null || true
cp "\${BUILD_DIR}/docs/LICENSING.md" "\${STAGE}/LICENSING.md" 2>/dev/null || true
cp "\${BUILD_DIR}/docs/OIDC.md" "\${STAGE}/OIDC.md" 2>/dev/null || true
# Signed evaluation token (issue locally before package: scripts/trial-tool.py)
if [[ -f "\${BUILD_DIR}/trial.token" ]]; then
  cp "\${BUILD_DIR}/trial.token" "\${STAGE}/trial.token"
elif [[ -f "\${BUILD_DIR}/dist/trial.token" ]]; then
  cp "\${BUILD_DIR}/dist/trial.token" "\${STAGE}/trial.token"
fi
cp "\${BUILD_DIR}/scripts/install-deps.sh" "\${STAGE}/scripts/" 2>/dev/null || true
for _cf in install-confidential-kata.sh install-confidential-spire.sh install-confidential-fabric.sh enable-confidential-production.sh; do
  cp "\${BUILD_DIR}/scripts/\${_cf}" "\${STAGE}/scripts/" 2>/dev/null || true
  chmod +x "\${STAGE}/scripts/\${_cf}" 2>/dev/null || true
done
mkdir -p "\${STAGE}/charts" "\${STAGE}/deploy"
cp -a "\${BUILD_DIR}/charts/zyvor-confidential-kata" "\${STAGE}/charts/" 2>/dev/null || true
cp -a "\${BUILD_DIR}/deploy/confidential" "\${STAGE}/deploy/" 2>/dev/null || true
command -v virtctl &>/dev/null && cp "\$(command -v virtctl)" "\${STAGE}/virtctl" 2>/dev/null && chmod +x "\${STAGE}/virtctl" || true

LIB="\${BUILD_DIR}/scripts/lib"
cp "\${LIB}/package-install.sh" "\${STAGE}/install.sh"
cp "\${LIB}/package-client-install.sh" "\${STAGE}/install-client-deps.sh"
cp "\${LIB}/package-client-test.sh" "\${STAGE}/test-package.sh"
mkdir -p "\${STAGE}/.package-lib"
cp "\${LIB}/package-ui.sh" "\${STAGE}/.package-lib/"
cp "\${LIB}/package-auth-bootstrap.sh" "\${STAGE}/.package-lib/"
cp "\${LIB}/install-everything.sh" "\${STAGE}/"
cp "\${LIB}/package-uninstall-lib.sh" "\${STAGE}/.package-lib/"
cp "\${LIB}/package-uninstall.sh" "\${STAGE}/uninstall.sh"
chmod +x "\${STAGE}/install.sh" "\${STAGE}/install-client-deps.sh" "\${STAGE}/test-package.sh" \
  "\${STAGE}/install-everything.sh" "\${STAGE}/uninstall.sh"
chmod +x "\${LIB}/write-customer-help.sh"
"\${LIB}/write-customer-help.sh" "\${STAGE}" "Ragnarok" k8s
cp "\${LIB}/START_HERE.txt" "\${STAGE}/"
cat > "\${STAGE}/.package-lib/product.meta" <<'META'
PRODUCT_NAME=Ragnarok
ACCESS_SCHEME=http
ACCESS_PORT=5010
ACCESS_PATH=
AUTO_FULL_INSTALL=0
FINISH_EXTRA_1='Start: set -a && source ragnarok.env && set +a && ./ragnarok'
FINISH_EXTRA_2=
FINISH_EXTRA_3=
META

cat > "\${STAGE}/nginx-frontend.conf.example" <<'NGX'
# Example: proxy UI + API (adjust paths and listen port)
server {
    listen 8080;
    root /opt/ragnarok/frontend/dist;
    index index.html;
    location /api/ {
        proxy_pass http://127.0.0.1:5010;
        proxy_http_version 1.1;
        proxy_set_header Host \$host;
    }
    location / { try_files \$uri \$uri/ /index.html; }
}
NGX

cat > "\${STAGE}/QUICKSTART.txt" <<'QEOF'
Ragnarok — 5-minute install
============================

1. tar xzf ragnarok-*-linux-amd64.tar.gz && cd ragnarok-*-linux-amd64
2. ./install.sh   (auto-detects kubeconfig; or --kubeconfig /path/to/config)
3. nano ragnarok.env   (DATABASE_URL, JWT_SECRET, etc.)
4. set -a && source ragnarok.env && set +a && ./ragnarok
5. Serve frontend/dist (nginx-frontend.conf.example) — UI on :8080, API on :5010
6. ./test-package.sh

More: README.txt

Packaged by Zyvor — zyvor.dev · Zyvor · © 2026
QEOF

cp "\${BUILD_DIR}/scripts/zyvor-branding/ZYVOR_INSTALL.txt" "\${STAGE}/ZYVOR_INSTALL.txt" 2>/dev/null || true

cat > "\${STAGE}/README.txt" <<README_EOF
Ragnarok ${VERSION} — Linux amd64 client bundle (proprietary)
============================================================

START: cat START_HERE.txt  |  full help: cat HELP.txt
TRIAL:  cat LICENSING.md   |  after 30 days: cat AFTER-TRIAL.md → sales@zyvor.dev

FluxVM (disposable VMs) is a separate Apache-2.0 / free product — this archive is
Ragnarok only. Download mirrors: GitHub Releases on zyvorai/fluxvm tagged ragnarok-v*.

WHAT IS IN THIS ARCHIVE
  ragnarok              API server (port 5010)
  frontend/dist/        React UI (serve via nginx — see nginx-frontend.conf.example)
  virtctl               Optional KubeVirt CLI
  install.sh, uninstall.sh
  install-client-deps.sh, test-package.sh, QUICKSTART.txt
  ragnarok.env.example
  LICENSING.md, AFTER-TRIAL.md, OIDC.md (optional SSO)

REQUIREMENTS: Linux x86_64, Kubernetes + KubeVirt, kubeconfig

CUSTOMER INSTALL
  tar xzf ragnarok-*-linux-amd64.tar.gz && cd ragnarok-*-linux-amd64
  ./install.sh
  Edit ragnarok.env (KUBECONFIG, DATABASE_URL, JWT_SECRET)
  Optional: RAGNAROK_LICENSE_KEY after trial (sales@zyvor.dev)
  ./ragnarok
  Configure nginx for frontend/dist (example included)

TEST: ./test-package.sh && curl http://127.0.0.1:5010/health
      curl http://127.0.0.1:5010/api/v1/license/status
UNINSTALL: ./uninstall.sh --yes [--remove-dir]
README_EOF

chmod +x "\${LIB}/finalize-customer-bundle.sh"
"\${LIB}/finalize-customer-bundle.sh" "\${STAGE}" "\${BUILD_DIR}" "Ragnarok" "${VERSION}"
for req in LICENSE LEGAL-INDEX.txt HELP.txt START_HERE.txt install.sh uninstall.sh README.txt QUICKSTART.txt install-client-deps.sh test-package.sh ragnarok frontend/dist/index.html; do
  test -e "\${STAGE}/\${req}" || { echo "missing \${req}" >&2; exit 1; }
done
echo "Customer bundle OK"

cd "\${OUT_DIR}"
tar czf "\${ARTIFACT}.tar.gz" "\${ARTIFACT}"
sha256sum "\${ARTIFACT}.tar.gz" | tee "\${ARTIFACT}.tar.gz.sha256"
ls -lh "\${ARTIFACT}.tar.gz"
REMOTE_PACK

TARBALL="${ARTIFACT}.tar.gz"
REMOTE_TARBALL="${OUT_DIR}/${TARBALL}"

if $FETCH; then
    pkg_remote_phase "Fetch to laptop"
    mkdir -p "${LOCAL_DIST}"
    scp -o StrictHostKeyChecking=no \
        "${REMOTE}:${REMOTE_TARBALL}" \
        "${REMOTE}:${OUT_DIR}/${TARBALL}.sha256" \
        "${LOCAL_DIST}/"
    (cd "${LOCAL_DIST}" && shasum -a 256 -c "${TARBALL}.sha256" 2>/dev/null || sha256sum -c "${TARBALL}.sha256") && pkg_ok "Checksum verified"
fi

pkg_remote_done "Ragnarok" "${REMOTE}:${REMOTE_TARBALL}" "${REMOTE}:${OUT_DIR}/${TARBALL}.sha256"
