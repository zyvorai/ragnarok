#!/usr/bin/env bash
# ============================================================================
# remote-api-smoke.sh — Reusable API smoke tests (local curl or remote via SSH)
#
# Usage (direct):
#   API_BASE=http://127.0.0.1:30062 UI_BASE=http://127.0.0.1:30061 \
#     ./scripts/lib/remote-api-smoke.sh
#
#   SMOKE_MODE=minimal ./scripts/lib/remote-api-smoke.sh
#
# Usage (source):
#   source scripts/lib/remote-api-smoke.sh
#   run_remote_api_smoke
# ============================================================================

set -euo pipefail

API_BASE="${API_BASE:-http://127.0.0.1:30062}"
UI_BASE="${UI_BASE:-http://127.0.0.1:30061}"
: "${ADMIN_PASS:?ADMIN_PASS not set. Export it, or ensure ~/.ragnarok/deploy-<host>.env exists from a prior deploy-prod.sh/deploy-all-remote.sh run.}"
ADMIN_USER="${ADMIN_USER:-admin}"
SMOKE_LOGIN_JSON="${SMOKE_LOGIN_JSON:-/tmp/ragnarok-smoke-login.json}"

SMOKE_PASS=0
SMOKE_FAIL=0

smoke_ok() {
    echo "  OK: $*" >&2
    SMOKE_PASS=$((SMOKE_PASS + 1))
}

smoke_fail() {
    echo "  FAIL: $*" >&2
    SMOKE_FAIL=$((SMOKE_FAIL + 1))
}

smoke_http_code() {
    curl -s -o /dev/null -w '%{http_code}' --connect-timeout 5 "$@"
}

smoke_test_endpoint() {
    local desc="$1"
    local code="$2"
    if [ "$code" -ge 200 ] && [ "$code" -lt 500 ]; then
        smoke_ok "$desc (HTTP $code)"
    else
        smoke_fail "$desc (HTTP $code)"
    fi
}

# Confidential fabric routes must return HTTP 200 (not 404 from stale backend).
smoke_test_endpoint_200() {
    local desc="$1"
    local code="$2"
    if [ "$code" = "200" ]; then
        smoke_ok "$desc (HTTP $code)"
    else
        smoke_fail "$desc (HTTP $code, expected 200)"
    fi
}

smoke_authed_get_200() {
    local desc="$1"
    local path="$2"
    local token="$3"
    local code
    code=$(smoke_http_code -H "Authorization: Bearer ${token}" "${API_BASE}${path}")
    smoke_test_endpoint_200 "$desc" "$code"
}

smoke_extract_token() {
    if command -v python3 &>/dev/null && [ -f "$SMOKE_LOGIN_JSON" ]; then
        python3 -c "import json; print(json.load(open('$SMOKE_LOGIN_JSON'))['token'])" 2>/dev/null || true
    elif command -v jq &>/dev/null && [ -f "$SMOKE_LOGIN_JSON" ]; then
        jq -r '.token // empty' "$SMOKE_LOGIN_JSON" 2>/dev/null || true
    else
        echo ""
    fi
}

smoke_login() {
    local code
    code=$(curl -s -o "$SMOKE_LOGIN_JSON" -w '%{http_code}' --connect-timeout 5 \
        -X POST "${API_BASE}/api/v1/auth/login" \
        -H "Content-Type: application/json" \
        -d "{\"username\":\"${ADMIN_USER}\",\"password\":\"${ADMIN_PASS}\"}")
    smoke_test_endpoint "POST /api/v1/auth/login" "$code"
    smoke_extract_token
}

smoke_login_no_mfa_required() {
    local body code
    body=$(curl -s -w '\n%{http_code}' --connect-timeout 5 \
        -X POST "${API_BASE}/api/v1/auth/login" \
        -H "Content-Type: application/json" \
        -d "{\"username\":\"${ADMIN_USER}\",\"password\":\"${ADMIN_PASS}\"}")
    code=$(echo "$body" | tail -n1)
    body=$(echo "$body" | sed '$d')
    if [ "$code" = "401" ] && echo "$body" | grep -q 'mfa_required'; then
        smoke_fail "Login without mfa_code should not return mfa_required for default admin (HTTP $code)"
    elif [ "$code" -ge 200 ] && [ "$code" -lt 300 ]; then
        smoke_ok "Login without mfa_code (policy off, HTTP $code)"
    else
        smoke_ok "Login check completed (HTTP $code)"
    fi
}

smoke_authed_get() {
    local desc="$1"
    local path="$2"
    local token="$3"
    local code
    code=$(smoke_http_code -H "Authorization: Bearer ${token}" "${API_BASE}${path}")
    smoke_test_endpoint "$desc" "$code"
}

# When cluster metrics report VMs, list endpoint should not return empty (cluster-wide scope).
smoke_vm_list_matches_cluster_metrics() {
    local token="$1"
    local vms_file metrics_file vms_code metrics_code
    vms_file=$(mktemp)
    metrics_file=$(mktemp)
    vms_code=$(curl -s -o "$vms_file" -w '%{http_code}' --connect-timeout 5 \
        -H "Authorization: Bearer ${token}" "${API_BASE}/api/v1/vms?per_page=5")
    metrics_code=$(curl -s -o "$metrics_file" -w '%{http_code}' --connect-timeout 5 \
        -H "Authorization: Bearer ${token}" "${API_BASE}/api/v1/metrics/cluster")
    if [ "$vms_code" != "200" ] || [ "$metrics_code" != "200" ]; then
        smoke_fail "VM list / cluster metrics must return HTTP 200 (got vms=${vms_code} metrics=${metrics_code})"
        rm -f "$vms_file" "$metrics_file"
        return
    fi
    if command -v python3 &>/dev/null; then
        if python3 - "$vms_file" "$metrics_file" <<'PY' 2>/dev/null; then
import json, sys
vms_path, metrics_path = sys.argv[1], sys.argv[2]
with open(vms_path) as f:
    vms = json.load(f)
with open(metrics_path) as f:
    metrics = json.load(f)
cluster_total = int(metrics.get("total_vms", 0) or 0)
list_total = int(vms.get("total", len(vms.get("items", []))) or 0)
if cluster_total > 0 and list_total == 0:
    sys.exit(1)
sys.exit(0)
PY
            smoke_ok "VM list total aligns with cluster metrics (cluster-wide)"
        else
            smoke_fail "VM list empty while cluster metrics report VMs (namespace scope bug?)"
        fi
    else
        smoke_ok "VM list / cluster metrics check skipped (no python3)"
    fi
    rm -f "$vms_file" "$metrics_file"
}

run_remote_api_smoke_minimal() {
    echo "  API smoke (minimal): ${API_BASE}" >&2
    SMOKE_PASS=0
    SMOKE_FAIL=0

    local ui_code
    ui_code=$(smoke_http_code "${UI_BASE}/")
    smoke_test_endpoint "GET frontend (UI)" "$ui_code"

    smoke_test_endpoint "GET /health" "$(smoke_http_code "${API_BASE}/health")"
    smoke_test_endpoint "GET /ready" "$(smoke_http_code "${API_BASE}/ready")"

    local token
    token=$(smoke_login)
    if [ -n "$token" ]; then
        smoke_authed_get "GET /api/v1/vms" "/api/v1/vms" "$token"
        smoke_vm_list_matches_cluster_metrics "$token"
        smoke_authed_get "GET /api/v1/rbac/matrix" "/api/v1/rbac/matrix" "$token"
    else
        smoke_fail "No JWT from login — skipping authed checks"
    fi

    rm -f "$SMOKE_LOGIN_JSON"
    echo "  Smoke results: ${SMOKE_PASS} passed, ${SMOKE_FAIL} failed" >&2
    [ "$SMOKE_FAIL" -eq 0 ]
}

run_remote_api_smoke() {
    echo "  API smoke (full): ${API_BASE}" >&2
    SMOKE_PASS=0
    SMOKE_FAIL=0

    local ui_code
    ui_code=$(smoke_http_code "${UI_BASE}/")
    smoke_test_endpoint "GET frontend (UI)" "$ui_code"

    smoke_test_endpoint "GET /health" "$(smoke_http_code "${API_BASE}/health")"
    smoke_test_endpoint "GET /ready" "$(smoke_http_code "${API_BASE}/ready")"

    smoke_login_no_mfa_required

    local token
    token=$(smoke_login)
    if [ -z "$token" ]; then
        smoke_fail "No JWT from login — skipping authed checks"
        rm -f "$SMOKE_LOGIN_JSON"
        echo "  Smoke results: ${SMOKE_PASS} passed, ${SMOKE_FAIL} failed" >&2
        return 1
    fi

    smoke_authed_get "GET /api/v1/auth/permissions" "/api/v1/auth/permissions" "$token"
    smoke_authed_get "GET /api/v1/vms" "/api/v1/vms" "$token"
    smoke_vm_list_matches_cluster_metrics "$token"
    smoke_authed_get "GET /api/v1/metrics/cluster" "/api/v1/metrics/cluster" "$token"
    smoke_authed_get "GET /api/v1/metrics/incidents" "/api/v1/metrics/incidents" "$token"
    smoke_authed_get "GET /api/v1/migrations" "/api/v1/migrations?per_page=10" "$token"
    smoke_authed_get "GET /api/v1/rbac/matrix" "/api/v1/rbac/matrix" "$token"
    smoke_authed_get "GET /api/v1/rbac/custom-roles" "/api/v1/rbac/custom-roles" "$token"
    smoke_authed_get "GET /api/v1/namespaces" "/api/v1/namespaces" "$token"
    smoke_authed_get "GET /api/v1/auth/mfa/status" "/api/v1/auth/mfa/status" "$token"
    smoke_authed_get "GET /api/v1/auth/sessions" "/api/v1/auth/sessions" "$token"
    smoke_authed_get "GET /api/v1/settings/security" "/api/v1/settings/security" "$token"
    smoke_authed_get "GET /api/v1/intelligence/forecast/cluster" "/api/v1/intelligence/forecast/cluster" "$token"
    smoke_authed_get "GET /api/v1/intelligence/federation/summary" "/api/v1/intelligence/federation/summary" "$token"
    smoke_authed_get_200 "GET /confidential/spire/status" "/api/v1/confidential/spire/status" "$token"
    smoke_authed_get_200 "GET /confidential/trust/quarantine" "/api/v1/confidential/trust/quarantine" "$token"
    smoke_authed_get_200 "GET /confidential/capabilities" "/api/v1/confidential/capabilities" "$token"
    smoke_test_endpoint_200 "GET /confidential/composite/status" \
        "$(smoke_http_code "${API_BASE}/api/v1/confidential/composite/status")"
    smoke_authed_get_200 "GET /confidential/trust-scores" "/api/v1/confidential/trust-scores" "$token"
    smoke_authed_get_200 "GET /confidential/sovereign/status" "/api/v1/confidential/sovereign/status" "$token"
    smoke_authed_get_200 "GET /confidential/images" "/api/v1/confidential/images" "$token"

    # Platform ecosystem (v4/v6/v7/v8 verticals + production depth)
    smoke_authed_get "GET /platform/phases" "/api/v1/platform/phases" "$token"
    smoke_authed_get "GET /platform/ecosystem/v8" "/api/v1/platform/ecosystem/v8" "$token"
    smoke_authed_get "GET /platform/v8/phases" "/api/v1/platform/v8/phases?from=841&to=850" "$token"
    smoke_authed_get "GET /platform/v7/hyperscale/snapshot" "/api/v1/platform/v7/hyperscale/snapshot" "$token"
    smoke_authed_get "GET /platform/v6/quantum-edge/snapshot" "/api/v1/platform/v6/quantum-edge/snapshot" "$token"
    smoke_authed_get "GET /platform/v4/biotech/snapshot" "/api/v1/platform/v4/biotech/snapshot" "$token"
    smoke_authed_get "GET /platform/v4/climate/snapshot" "/api/v1/platform/v4/climate/snapshot" "$token"
    smoke_authed_get "GET /platform/v4/telco-5g/snapshot" "/api/v1/platform/v4/telco-5g/snapshot" "$token"
    smoke_authed_get "GET /platform/v4/water-utility/snapshot" "/api/v1/platform/v4/water-utility/snapshot" "$token"
    smoke_authed_get "GET /platform/multicloud/sync/live" "/api/v1/platform/multicloud/sync/live" "$token"
    smoke_authed_get "GET /platform/edge/swarm-robotics" "/api/v1/platform/edge/swarm-robotics" "$token"
    smoke_authed_get "GET /platform/v5/agentic/mcp" "/api/v1/platform/v5/agentic/mcp" "$token"
    smoke_authed_get "GET /platform/v5/api-unification/grpc" "/api/v1/platform/v5/api-unification/grpc" "$token"
    smoke_authed_get_200 "GET /confidential/kata/templates" "/api/v1/confidential/kata/templates" "$token"
    smoke_authed_get_200 "GET /platform/v8/edge-ai/snapshot" "/api/v1/platform/v8/edge-ai/snapshot" "$token"
    smoke_authed_get_200 "GET /confidential/kata/hotplug" "/api/v1/confidential/kata/hotplug" "$token"

    local placement_code
    placement_code=$(curl -s -o /dev/null -w '%{http_code}' --connect-timeout 5 \
        -X POST "${API_BASE}/api/v1/intelligence/placement/confidential" \
        -H "Authorization: Bearer ${token}" \
        -H "Content-Type: application/json" \
        -d '{"vm_id":"smoke","confidential":{"enabled":true,"tee":"sev-snp","attestation":{"required":true,"policy":"standard"},"isolation":{"vtpm":true,"encryptedState":true,"debugAllowed":false}}}')
    smoke_test_endpoint "POST /intelligence/placement/confidential" "$placement_code"

    local copilot_code
    copilot_code=$(curl -s -o /dev/null -w '%{http_code}' --connect-timeout 5 \
        -X POST "${API_BASE}/api/v1/intelligence/copilot/ask" \
        -H "Authorization: Bearer ${token}" \
        -H "Content-Type: application/json" \
        -d '{"question":"cluster health check"}')
    smoke_test_endpoint "POST /api/v1/intelligence/copilot/ask" "$copilot_code"

    rm -f "$SMOKE_LOGIN_JSON"
    echo "  Smoke results: ${SMOKE_PASS} passed, ${SMOKE_FAIL} failed" >&2
    [ "$SMOKE_FAIL" -eq 0 ]
}

# Direct execution or `bash -s` (stdin): BASH_SOURCE[0] is empty; sourcing leaves it set.
if [[ -z "${BASH_SOURCE[0]:-}" ]] || [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    case "${SMOKE_MODE:-full}" in
        minimal)
            run_remote_api_smoke_minimal
            ;;
        *)
            run_remote_api_smoke
            ;;
    esac
fi
