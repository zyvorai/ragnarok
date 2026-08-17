#!/usr/bin/env bash
# API smoke for full confidential platform (all waves).
set -euo pipefail

API_BASE="${API_BASE:-http://127.0.0.1:30062}"
ADMIN_USER="${ADMIN_USER:-admin}"
: "${ADMIN_PASS:?ADMIN_PASS not set. Export it, or ensure ~/.ragnarok/deploy-<host>.env exists from a prior deploy-prod.sh/deploy-all-remote.sh run.}"

fail() { echo "FAIL: $*" >&2; exit 1; }
ok() { echo "  OK: $*"; }

echo "=== Confidential platform API verify (${API_BASE}) ==="

token=$(curl -sf -X POST "${API_BASE}/api/v1/auth/login" \
  -H 'Content-Type: application/json' \
  -d "{\"username\":\"${ADMIN_USER}\",\"password\":\"${ADMIN_PASS}\"}" \
  | python3 -c "import sys,json; print(json.load(sys.stdin)['token'])") || fail "login"

auth=(-H "Authorization: Bearer ${token}")

# Capabilities + attestation mode
caps=$(curl -sf "${API_BASE}/api/v1/confidential/capabilities" "${auth[@]}")
echo "${caps}" | python3 -c "
import json,sys
d=json.load(sys.stdin).get('data',{})
assert 'attestationMode' in d, 'attestationMode'
assert 'schedulerWebhook' in d, 'schedulerWebhook'
print('  attestationMode:', d.get('attestationMode'))
print('  webhook TLS:', d.get('schedulerWebhook',{}).get('tlsListener'))
"
ok "GET /confidential/capabilities"

# Runtime pools
code=$(curl -s -o /tmp/pools.json -w '%{http_code}' "${API_BASE}/api/v1/confidential/runtime-pools" "${auth[@]}")
[ "$code" = "200" ] || fail "runtime-pools HTTP $code"
ok "GET /confidential/runtime-pools"

# Firmware inventory
code=$(curl -s -o /tmp/fw.json -w '%{http_code}' "${API_BASE}/api/v1/confidential/firmware-inventory" "${auth[@]}")
[ "$code" = "200" ] || fail "firmware-inventory HTTP $code"
ok "GET /confidential/firmware-inventory"

# GPU quota usage
code=$(curl -s -o /tmp/gpu.json -w '%{http_code}' "${API_BASE}/api/v1/confidential/gpu-quota-usage" "${auth[@]}")
[ "$code" = "200" ] || fail "gpu-quota-usage HTTP $code"
ok "GET /confidential/gpu-quota-usage"

# Fabric readiness
code=$(curl -s -o /tmp/fabric.json -w '%{http_code}' "${API_BASE}/api/v1/confidential/fabric/readiness" "${auth[@]}")
[ "$code" = "200" ] || fail "fabric/readiness HTTP $code"
ok "GET /confidential/fabric/readiness"

# Platform summary (Phase 11)
code=$(curl -s -o /tmp/summary.json -w '%{http_code}' "${API_BASE}/api/v1/confidential/platform/summary" "${auth[@]}")
[ "$code" = "200" ] || fail "platform/summary HTTP $code"
python3 -c "
import json
d=json.load(open('/tmp/summary.json')).get('data',{})
assert 'phase' in d, 'phase'
assert 'poolsReady' in d, 'poolsReady'
print('  phase:', d.get('phase'))
"
ok "GET /confidential/platform/summary"

# Trust policy validate (Phase 12)
code=$(curl -s -o /tmp/tpv.json -w '%{http_code}' \
  -X POST "${API_BASE}/api/v1/confidential/trust-policy/validate" \
  "${auth[@]}" -H 'Content-Type: application/json' \
  -d '{"policy":{"require":["attestation_required"]}}')
[ "$code" = "200" ] || fail "trust-policy/validate HTTP $code"
ok "POST /confidential/trust-policy/validate"

# Ecosystem phase catalog (16–890)
code=$(curl -s -o /tmp/phases.json -w '%{http_code}' "${API_BASE}/api/v1/platform/phases" "${auth[@]}")
[ "$code" = "200" ] || fail "platform/phases HTTP $code"
python3 -c "
import json
d=json.load(open('/tmp/phases.json')).get('data',{})
assert d.get('fromPhase') == 16
to = d.get('toPhase', 0)
assert to >= 65, f'unexpected toPhase {to}'
print('  phases:', d.get('shipped'), 'shipped,', d.get('planned'), 'planned, range', d.get('fromPhase'), '-', to)
"
ok "GET /platform/phases"

# Kata K2/K3/K12 (multi-track)
for path in kata/catalog kata/templates kata/inventory kata/preflight; do
  code=$(curl -s -o /dev/null -w '%{http_code}' "${API_BASE}/api/v1/confidential/${path}" "${auth[@]}")
  [ "$code" = "200" ] || fail "${path} HTTP $code"
  ok "GET /confidential/${path}"
done

code=$(curl -s -o /tmp/k12.json -w '%{http_code}' \
  -X POST "${API_BASE}/api/v1/confidential/kata/init-data/validate" \
  "${auth[@]}" -H 'Content-Type: application/json' \
  -d '{"policy":"{\"require\":[\"attestation\"]}"}')
[ "$code" = "200" ] || fail "kata/init-data/validate HTTP $code"
python3 -c "
import json
d=json.load(open('/tmp/k12.json')).get('data',{})
assert d.get('valid') is True, d
assert 'policyHash' in d
"
ok "POST /confidential/kata/init-data/validate"

# SPIRE + sovereign
for path in spire/status sovereign/status; do
  code=$(curl -s -o /dev/null -w '%{http_code}' "${API_BASE}/api/v1/confidential/${path}" "${auth[@]}")
  [ "$code" = "200" ] || fail "${path} HTTP $code"
  ok "GET /confidential/${path}"
done

# Scheduler admit (advisory)
code=$(curl -s -o /tmp/admit.json -w '%{http_code}' \
  -X POST "${API_BASE}/api/v1/confidential/scheduler/admit" \
  "${auth[@]}" -H 'Content-Type: application/json' \
  -d '{"runtimePoolRef":"pool-standard-confidential-snp","placementRequire":["confidential"]}')
[ "$code" = "200" ] || fail "scheduler/admit HTTP $code"
ok "POST /confidential/scheduler/admit"

# Governance audit export (admin)
code=$(curl -s -o /tmp/export.json -w '%{http_code}' \
  "${API_BASE}/api/v1/governance/confidential-audit/export?limit=10" "${auth[@]}")
[ "$code" = "200" ] || fail "audit/export HTTP $code"
ok "GET /governance/confidential-audit/export"

# Run legacy fabric e2e if present (skip when caller already ran full API smoke)
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ -f "${SCRIPT_DIR}/confidential-fabric-e2e.sh" ] && [ "${CONFIDENTIAL_SKIP_EMBEDDED_SMOKE:-}" != "1" ]; then
  API_BASE="${API_BASE}" UI_BASE="${UI_BASE:-${API_BASE%:*}:30061}" \
    "${SCRIPT_DIR}/confidential-fabric-e2e.sh" || fail "confidential-fabric-e2e failed"
fi

echo "=== Confidential platform API verify passed ==="
