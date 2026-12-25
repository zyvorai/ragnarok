#!/usr/bin/env bash
# Publishes dist/ragnarok-<version>-linux-amd64.tar.gz as a PUBLIC GitHub Release
# on the FluxVM repo (binary-only distribution — Ragnarok source stays private).
# FluxVM itself remains Apache-2.0 / free; this asset is the proprietary Ragnarok trial.
#
# Usage: scripts/publish-trial-release.sh <version> [repo]
#   scripts/publish-trial-release.sh 0.5.1
#   scripts/publish-trial-release.sh 0.5.1 zyvorai/fluxvm
#
# Prereq: ./scripts/package-binary-remote.sh <linux-host> <ssh-user> --fetch
# Package must include signed trial.token (issued by package-binary-remote.sh).
set -euo pipefail

VERSION="${1:?usage: $0 <version> [repo]}"
REPO="${2:-zyvorai/fluxvm}"

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PKG="${REPO_ROOT}/dist/ragnarok-${VERSION}-linux-amd64.tar.gz"
CHECKSUM_FILE="${PKG}.sha256"
TAG="ragnarok-v${VERSION}"

if [ ! -f "${PKG}" ] || [ ! -f "${CHECKSUM_FILE}" ]; then
  echo "error: ${PKG} (or .sha256) not found — run:" >&2
  echo "  ./scripts/package-binary-remote.sh <linux-host> <ssh-user> --fetch" >&2
  exit 1
fi

if ! tar -tzf "${PKG}" | grep -q 'trial\.token$'; then
  echo "error: ${PKG} is missing trial.token — re-run package-binary-remote.sh with secrets/" >&2
  exit 1
fi

SHA="$(cut -d' ' -f1 "${CHECKSUM_FILE}")"

NOTES="$(cat <<EOF
## Ragnarok ${VERSION} — evaluation binary (signed trial.token)

Proprietary **Ragnarok** control plane for KubeVirt VMs (React UI + Rust API).
**No source code** in this release — Ragnarok lives in a private repo.

> **FluxVM** (this repository) stays **Apache-2.0 / free**. This asset is Ragnarok only.
> FluxVM needs no licence. Ragnarok evaluation uses a signed \`trial.token\` (Ed25519 JWT).

### Install

\`\`\`bash
curl -LO https://github.com/${REPO}/releases/download/${TAG}/ragnarok-${VERSION}-linux-amd64.tar.gz
curl -LO https://github.com/${REPO}/releases/download/${TAG}/ragnarok-${VERSION}-linux-amd64.tar.gz.sha256
sha256sum -c ragnarok-${VERSION}-linux-amd64.tar.gz.sha256
tar xzf ragnarok-${VERSION}-linux-amd64.tar.gz
cd ragnarok-${VERSION}-linux-amd64
ls -l trial.token                 # keep beside ./ragnarok
./install.sh
# edit ragnarok.env — then: set -a && source ragnarok.env && set +a && ./ragnarok
curl -s http://127.0.0.1:5010/api/v1/license/status
\`\`\`

Optional: \`export RAGNAROK_TRIAL_TOKEN=\"\$(cat trial.token)\"\`  
Helm: \`--set license.key=<jwt>\` (same JWT as the file).

Requires Linux x86_64, Kubernetes + **KubeVirt**, and a kubeconfig.

### After the token expires

Email **sales@zyvor.dev** for a renewed signed token. See \`LICENSING.md\` /
\`AFTER-TRIAL.md\` inside the archive.

### Docs

- https://zyvor.dev/docs/ragnarok
- https://zyvor.dev/docs/ragnarok-manual

SHA256: \`${SHA}\`
EOF
)"

echo "==> Publishing PUBLIC release:"
echo "    Repo:  ${REPO}"
echo "    Tag:   ${TAG}"
echo "    Asset: $(basename "${PKG}") ($(du -h "${PKG}" | cut -f1))"

if gh release view "${TAG}" --repo "${REPO}" >/dev/null 2>&1; then
  echo "==> Release ${TAG} exists — uploading assets"
  gh release upload "${TAG}" --repo "${REPO}" --clobber "${PKG}" "${CHECKSUM_FILE}"
else
  gh release create "${TAG}" \
    --repo "${REPO}" \
    --title "Ragnarok ${VERSION} (evaluation binary)" \
    --notes "${NOTES}" \
    "${PKG}" \
    "${CHECKSUM_FILE}"
fi

echo "OK: https://github.com/${REPO}/releases/tag/${TAG}"
