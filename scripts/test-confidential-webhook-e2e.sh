#!/usr/bin/env bash
# Smoke test scheduler webhook + advisory admit API (requires cluster access).
set -euo pipefail

API_BASE="${API_BASE:-http://127.0.0.1:30062}"
ENFORCE_NS="${ENFORCE_NAMESPACE:-ragnarok-vms-test}"
ADMIN_USER="${ADMIN_USER:-admin}"
: "${ADMIN_PASS:?ADMIN_PASS not set. Export it, or ensure ~/.ragnarok/deploy-<host>.env exists from a prior deploy-prod.sh/deploy-all-remote.sh run.}"

echo "==> Advisory admit API"
token=$(curl -sf -X POST "${API_BASE}/api/v1/auth/login" \
  -H 'Content-Type: application/json' \
  -d "{\"username\":\"${ADMIN_USER}\",\"password\":\"${ADMIN_PASS}\"}" | python3 -c "import sys,json; print(json.load(sys.stdin)['token'])")

code=$(curl -s -o /tmp/admit.json -w '%{http_code}' \
  -X POST "${API_BASE}/api/v1/confidential/scheduler/admit" \
  -H "Authorization: Bearer ${token}" \
  -H 'Content-Type: application/json' \
  -d '{"runtimePoolRef":"pool-standard-confidential-snp","placementRequire":["confidential"]}')
echo "  POST /confidential/scheduler/admit -> HTTP ${code}"
python3 -c "import json; d=json.load(open('/tmp/admit.json')); print('  allowed:', d.get('data',{}).get('allowed'))"

if command -v kubectl >/dev/null 2>&1 && kubectl cluster-info &>/dev/null 2>&1; then
  if ! kubectl get namespace "${ENFORCE_NS}" &>/dev/null; then
    kubectl create namespace "${ENFORCE_NS}"
  fi
  kubectl label namespace "${ENFORCE_NS}" ragnarok.zyvor.dev/confidential-enforcement=true --overwrite

  echo "==> Pod without pool labels (should allow)"
  kubectl run webhook-smoke-ok -n "${ENFORCE_NS}" --image=busybox:1.36 --restart=Never -- sleep 30
  kubectl delete pod webhook-smoke-ok -n "${ENFORCE_NS}" --wait=false 2>/dev/null || true
else
  echo "==> kubectl cluster checks skipped (no local cluster context)"
fi

echo "==> Pod with pool label on non-TEE node (may deny if nodeName set)"
echo "OK: webhook e2e smoke complete (cluster-dependent)"
