#!/usr/bin/env bash
# Ragnarok — one-command client install (extracted tarball).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"

echo ""
echo "╔══════════════════════════════════════════════════════════╗"
echo "║  Ragnarok client install                                 ║"
echo "╚══════════════════════════════════════════════════════════╝"
echo ""

echo "► Step 1/4 — Dependencies…"
[ -x ./install-client-deps.sh ] && sudo ./install-client-deps.sh || true

echo ""
echo "► Step 2/4 — Configuration…"
if [ -f ragnarok.env.example ] && [ ! -f ragnarok.env ]; then
  cp ragnarok.env.example ragnarok.env
  echo "  Created ragnarok.env — set KUBECONFIG, DATABASE_URL, JWT_SECRET"
fi

echo ""
echo "► Step 3/4 — Verify…"
test -x ./ragnarok && test -f ./frontend/dist/index.html || { echo "ERROR: missing binary or UI"; exit 1; }
echo "  OK: ragnarok + frontend/dist"

echo ""
echo "► Step 4/4 — Test…"
[ -x ./test-package.sh ] && ./test-package.sh || true

echo ""
echo "  Remove: ./uninstall.sh --yes  (add --remove-dir to delete this folder)"
echo "══════════════════════════════════════════════════════════"
echo "  Start API:  set -a && source ragnarok.env && set +a && ./ragnarok"
echo "  UI:         serve frontend/dist (see nginx-frontend.conf.example)"
echo "  API:        http://<host>:5010/health"
echo "  Help:       cat README.txt"
echo "  Remove: ./uninstall.sh --yes  (add --remove-dir to delete this folder)"
echo "══════════════════════════════════════════════════════════"
