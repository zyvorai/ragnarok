#!/bin/bash
# KubeVM Studio Backend - API Testing Script

set -e

BASE_URL="${BASE_URL:-http://localhost:8080}"
TOKEN=""

echo "🧪 KubeVM Studio Backend API Tests"
echo "Base URL: $BASE_URL"
echo ""

# Colors
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Test function
test_endpoint() {
    local method=$1
    local endpoint=$2
    local description=$3
    local data=$4
    local expect_auth=$5

    echo -n "Testing: $description... "

    local headers=(-H "Content-Type: application/json")
    if [ "$expect_auth" = "auth" ] && [ -n "$TOKEN" ]; then
        headers+=(-H "Authorization: Bearer $TOKEN")
    fi

    if [ -n "$data" ]; then
        response=$(curl -s -w "\n%{http_code}" -X "$method" "${headers[@]}" -d "$data" "$BASE_URL$endpoint" 2>/dev/null || echo "000")
    else
        response=$(curl -s -w "\n%{http_code}" -X "$method" "${headers[@]}" "$BASE_URL$endpoint" 2>/dev/null || echo "000")
    fi

    http_code=$(echo "$response" | tail -n1)
    body=$(echo "$response" | head -n-1)

    if [ "$http_code" -ge 200 ] && [ "$http_code" -lt 300 ]; then
        echo -e "${GREEN}✓${NC} ($http_code)"
        [ -n "$body" ] && echo "$body" | jq -C '.' 2>/dev/null || echo "$body"
    elif [ "$http_code" -ge 400 ] && [ "$http_code" -lt 500 ]; then
        echo -e "${YELLOW}⚠${NC} ($http_code)"
        [ -n "$body" ] && echo "$body" | jq -C '.' 2>/dev/null || echo "$body"
    else
        echo -e "${RED}✗${NC} ($http_code)"
        [ -n "$body" ] && echo "$body"
    fi
    echo ""
}

# 1. Health Checks
echo "═══════════════════════════════════════"
echo "1. Health Checks"
echo "═══════════════════════════════════════"
test_endpoint GET "/health" "Health check"
test_endpoint GET "/ready" "Readiness check"

# 2. Authentication
echo "═══════════════════════════════════════"
echo "2. Authentication"
echo "═══════════════════════════════════════"
ADMIN_USER="${ADMIN_USER:-admin}"
ADMIN_PASS="${ADMIN_PASS:-}"

if [ -z "$ADMIN_PASS" ]; then
    echo -e "${YELLOW}⚠${NC} ADMIN_PASS not set. Set it to test login:"
    echo "  ADMIN_PASS=your-password ./scripts/test-api.sh"
    echo "Skipping authentication tests."
    echo ""
else
    login_response=$(curl -s -X POST "$BASE_URL/api/v1/auth/login" \
        -H "Content-Type: application/json" \
        -d "{\"username\":\"$ADMIN_USER\",\"password\":\"$ADMIN_PASS\"}")
    TOKEN=$(echo "$login_response" | jq -r '.token' 2>/dev/null)

    if [ -n "$TOKEN" ] && [ "$TOKEN" != "null" ]; then
        echo -e "${GREEN}✓${NC} Login successful"
        echo "Token: ${TOKEN:0:50}..."
    else
        echo -e "${RED}✗${NC} Login failed"
        echo "$login_response"
    fi
fi
echo ""

test_endpoint POST "/api/v1/auth/refresh" "Token refresh" '{"refresh_token":"dummy"}' auth

# 3. VM Operations
echo "═══════════════════════════════════════"
echo "3. VM Operations"
echo "═══════════════════════════════════════"
test_endpoint GET "/api/v1/vms" "List VMs" "" auth

# Create VM (may fail if cluster not available)
test_endpoint POST "/api/v1/vms" "Create VM" '{
  "name": "test-vm-'$(date +%s)'",
  "cpu": 1,
  "memory": "1Gi",
  "disk": "5Gi",
  "image": "quay.io/containerdisks/fedora:latest"
}' auth

# VM details (using a likely VM name)
test_endpoint GET "/api/v1/vms/test-vm" "Get VM details" "" auth

# 4. Metrics
echo "═══════════════════════════════════════"
echo "4. Metrics"
echo "═══════════════════════════════════════"
test_endpoint GET "/api/v1/vms/test-vm/metrics" "VM metrics" "" auth
test_endpoint GET "/api/v1/metrics/cluster" "Cluster metrics" "" auth

# 5. Console
echo "═══════════════════════════════════════"
echo "5. Console (WebSocket endpoints - HTTP test)"
echo "═══════════════════════════════════════"
echo "Note: WebSocket endpoints require WebSocket client"
echo "Try: websocat ws://localhost:8080/api/v1/vms/test-vm/console?type=vnc"
echo ""

# 6. Networks
echo "═══════════════════════════════════════"
echo "6. Network Management"
echo "═══════════════════════════════════════"
test_endpoint GET "/api/v1/networks" "List networks" "" auth

# 7. Storage
echo "═══════════════════════════════════════"
echo "7. Storage Management"
echo "═══════════════════════════════════════"
test_endpoint GET "/api/v1/storage/volumes" "List volumes" "" auth

# 8. AI Features
echo "═══════════════════════════════════════"
echo "8. AI Auto-Healer"
echo "═══════════════════════════════════════"
test_endpoint GET "/api/v1/ai/heal/stats" "Healing stats" "" auth
test_endpoint POST "/api/v1/ai/heal/test-vm" "Trigger auto-heal" "" auth

echo "═══════════════════════════════════════"
echo "9. AI Resource Optimizer"
echo "═══════════════════════════════════════"
test_endpoint GET "/api/v1/ai/recommendations/test-vm" "VM recommendations" "" auth
test_endpoint GET "/api/v1/ai/recommendations/cluster" "Cluster recommendations" "" auth

echo "═══════════════════════════════════════"
echo "10. AI Predictive Scaler"
echo "═══════════════════════════════════════"
test_endpoint GET "/api/v1/ai/predict/test-vm" "Predict scaling" "" auth
test_endpoint GET "/api/v1/ai/predict/cluster-plan" "Cluster scaling plan" "" auth

echo "═══════════════════════════════════════"
echo "11. AI Anomaly Detection"
echo "═══════════════════════════════════════"
test_endpoint GET "/api/v1/ai/anomalies/test-vm" "Detect anomalies" "" auth
test_endpoint GET "/api/v1/ai/health-score/test-vm" "Health score" "" auth

echo "═══════════════════════════════════════"
echo "12. AI Cost Optimization"
echo "═══════════════════════════════════════"
test_endpoint GET "/api/v1/ai/cost/analyze/test-vm" "Cost analysis" "" auth
test_endpoint GET "/api/v1/ai/cost/cluster-report" "Cluster cost report" "" auth

echo "═══════════════════════════════════════"
echo "✅ API Testing Complete"
echo "═══════════════════════════════════════"
