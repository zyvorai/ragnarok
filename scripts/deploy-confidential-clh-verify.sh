#!/usr/bin/env bash
# Deploy a confidential SEV-SNP VM (Cloud Hypervisor fabric profile) via Ragnarok API.
set -euo pipefail

API_BASE="${API_BASE:-http://127.0.0.1:30062}"
ADMIN_USER="${ADMIN_USER:-admin}"
: "${ADMIN_PASS:?ADMIN_PASS not set. Export it, or ensure ~/.ragnarok/deploy-<host>.env exists from a prior deploy-prod.sh/deploy-all-remote.sh run.}"
VM_NAME="${VM_NAME:-clh-verify}"
NAMESPACE="${NAMESPACE:-ragnarok-vms}"

login_json="$(mktemp)"
trap 'rm -f "$login_json"' EXIT

echo "==> Login ${API_BASE}"
code=$(curl -sS -o "$login_json" -w '%{http_code}' -X POST "${API_BASE}/api/v1/auth/login" \
  -H 'Content-Type: application/json' \
  -d "{\"username\":\"${ADMIN_USER}\",\"password\":\"${ADMIN_PASS}\"}")
if [ "$code" != "200" ]; then
  echo "Login failed HTTP $code" >&2
  cat "$login_json" >&2
  exit 1
fi

token=$(python3 -c "import json; print(json.load(open('$login_json'))['token'])")

payload=$(cat <<EOF
{
  "name": "${VM_NAME}",
  "namespace": "${NAMESPACE}",
  "cpu": 2,
  "memory": "4Gi",
  "disk": "20Gi",
  "image": "quay.io/containerdisks/ubuntu:22.04",
  "network": "default",
  "auto_start": true,
  "cloud_init_use_secret": false,
  "labels": {
    "ragnarok.zyvor.dev/template-profile": "confidential-clh-snp",
    "ragnarok.zyvor.dev/hypervisor": "cloud-hypervisor",
    "ragnarok.zyvor.dev/tee": "sev-snp",
    "ragnarok.zyvor.dev/workload": "general"
  },
  "confidential": {
    "enabled": true,
    "tee": "sev-snp",
    "attestation": { "required": true, "policy": "strict" },
    "isolation": { "vtpm": true, "encryptedState": true, "debugAllowed": false },
    "secrets": { "releasePolicy": "attest-gated", "provider": "vault" }
  }
}
EOF
)

echo "==> Create confidential VM ${VM_NAME}"
create_out="$(mktemp)"
create_code=$(curl -sS -o "$create_out" -w '%{http_code}' -X POST "${API_BASE}/api/v1/vms" \
  -H "Authorization: Bearer ${token}" \
  -H 'Content-Type: application/json' \
  -d "$payload")
echo "HTTP ${create_code}"
cat "$create_out"
echo

if [ "$create_code" != "200" ] && [ "$create_code" != "201" ]; then
  if [ "$create_code" = "409" ]; then
    echo "VM already exists — fetching status"
  else
    exit 1
  fi
fi

echo "==> Poll VM status (up to 120s)"
for _ in $(seq 1 24); do
  st=$(curl -sS -H "Authorization: Bearer ${token}" \
    "${API_BASE}/api/v1/vms/${VM_NAME}?namespace=${NAMESPACE}" | python3 -c \
    "import json,sys; d=json.load(sys.stdin); print(d.get('status', d.get('phase','unknown')))" 2>/dev/null || echo "unknown")
  echo "  status: ${st}"
  case "${st,,}" in
    running|succeeded) echo "OK: VM is ${st}"; exit 0 ;;
    failed|error) echo "FAIL: VM ${st}"; exit 1 ;;
  esac
  sleep 5
done

echo "WARN: VM not Running yet — check cluster nodes / TEE labels"
exit 0
