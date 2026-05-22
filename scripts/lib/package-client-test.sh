#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"
PORT="${RAGNAROK_PORT:-5010}"
echo "== Ragnarok package test =="
test -x ./ragnarok && echo "  OK: ragnarok binary"
test -f ./frontend/dist/index.html && echo "  OK: frontend/dist"
if curl -sf "http://127.0.0.1:${PORT}/health" >/dev/null 2>&1; then
  echo "  OK: API health :${PORT}"
else
  echo "  SKIP: start API (see README.txt) then re-run"
fi
echo "Done."
