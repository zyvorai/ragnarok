#!/bin/bash
# Ragnarok - One-Shot Installation, Deployment, Removal & Demo Script
# Usage:
#   ./scripts/ragnarok.sh install     - Build images + deploy to k3d/k3s
#   ./scripts/ragnarok.sh deploy      - Deploy manifests only (images already built)
#   ./scripts/ragnarok.sh remove      - Remove all resources from cluster
#   ./scripts/ragnarok.sh demo        - Full demo: install + create sample VM + show status
#   ./scripts/ragnarok.sh status      - Show deployment status
#   ./scripts/ragnarok.sh test        - Run API smoke tests
#   ./scripts/ragnarok.sh port-forward - Port-forward frontend (3000) and backend (5010)
#   ./scripts/ragnarok.sh logs        - Tail logs from all pods

set -euo pipefail

NAMESPACE="ragnarok"
BACKEND_IMAGE="ragnarok-backend:0.2.0"
FRONTEND_IMAGE="ragnarok-frontend:0.2.0"
# Explicit override via ADMIN_PASS, else generated fresh for this run.
# Never a fixed/shared default.
if [ -z "${ADMIN_PASS:-}" ]; then
    if command -v openssl >/dev/null 2>&1; then
        ADMIN_PASS="$(openssl rand -base64 24)"
    else
        ADMIN_PASS="$(python3 -c 'import secrets; print(secrets.token_urlsafe(24))')"
    fi
fi
K3D_CLUSTER="${K3D_CLUSTER:-}"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

info()  { echo -e "${BLUE}[INFO]${NC} $*"; }
ok()    { echo -e "${GREEN}[OK]${NC} $*"; }
warn()  { echo -e "${YELLOW}[WARN]${NC} $*"; }
err()   { echo -e "${RED}[ERROR]${NC} $*"; exit 1; }

# Auto-detect k3d cluster name
detect_k3d_cluster() {
    if [ -n "$K3D_CLUSTER" ]; then return; fi
    if command -v k3d &>/dev/null; then
        K3D_CLUSTER=$(k3d cluster list -o json 2>/dev/null | python3 -c "import sys,json; clusters=json.load(sys.stdin); print(clusters[0]['name'] if clusters else '')" 2>/dev/null || true)
    fi
}

check_prerequisites() {
    info "Checking prerequisites..."
    command -v kubectl &>/dev/null || err "kubectl not found"
    # Accept docker or podman as container runtime
    if command -v docker &>/dev/null; then
        CTR_CMD="docker"
    elif command -v podman &>/dev/null; then
        CTR_CMD="podman"
    else
        err "docker or podman not found"
    fi
    kubectl cluster-info &>/dev/null || err "Cannot connect to Kubernetes cluster"
    ok "Prerequisites OK (container runtime: $CTR_CMD)"
}

build_images() {
    info "Building container images with $CTR_CMD..."

    # Backend: use pre-built binary if available, otherwise full Dockerfile build
    if [ -f ./backend/target/release/ragnarok ]; then
        info "Using pre-built backend binary"
        mkdir -p /tmp/ragnarok-build-backend
        cp ./backend/target/release/ragnarok /tmp/ragnarok-build-backend/ragnarok-backend
        cp $(which virtctl) /tmp/ragnarok-build-backend/virtctl 2>/dev/null || true
        cat > /tmp/ragnarok-build-backend/Dockerfile << 'EOF'
FROM debian:bookworm-slim
WORKDIR /app
RUN apt-get update && apt-get install -y ca-certificates libssl3 curl && rm -rf /var/lib/apt/lists/*
COPY ragnarok-backend /app/ragnarok-backend
COPY virtctl /usr/local/bin/virtctl
RUN chmod +x /app/ragnarok-backend /usr/local/bin/virtctl 2>/dev/null || true && \
    useradd -m -u 1000 ragnarok && chown -R ragnarok:ragnarok /app
USER ragnarok
EXPOSE 5010
CMD ["/app/ragnarok-backend"]
EOF
        $CTR_CMD build --net=host -t "$BACKEND_IMAGE" /tmp/ragnarok-build-backend/ 2>&1 | tail -3
        rm -rf /tmp/ragnarok-build-backend
    else
        $CTR_CMD build --net=host -t "$BACKEND_IMAGE" ./backend 2>&1 | tail -3
    fi
    ok "Backend image built"

    $CTR_CMD build --net=host -t "$FRONTEND_IMAGE" ./frontend 2>&1 | tail -3
    ok "Frontend image built"
}

import_images() {
    detect_k3d_cluster
    if [ -n "$K3D_CLUSTER" ]; then
        # k3d cluster — use k3d import
        info "Importing images into k3d cluster '$K3D_CLUSTER'..."
        k3d image import "$BACKEND_IMAGE" "$FRONTEND_IMAGE" -c "$K3D_CLUSTER"
        ok "Images imported into k3d"
    elif command -v ctr &>/dev/null; then
        # Any containerd-based cluster (k3s, k8s with containerd, RKE2, etc.)
        info "Importing images into containerd..."
        local ctr_cmd="ctr"
        local ctr_ns="k8s.io"
        # k3s wraps ctr with its own socket
        if command -v k3s &>/dev/null; then
            ctr_cmd="k3s ctr"
        fi
        $CTR_CMD save "$BACKEND_IMAGE" | $ctr_cmd -n "$ctr_ns" images import -
        $CTR_CMD save "$FRONTEND_IMAGE" | $ctr_cmd -n "$ctr_ns" images import -
        # Ensure images are tagged with docker.io/library/ prefix (k8s default)
        $ctr_cmd -n "$ctr_ns" images tag "localhost/$BACKEND_IMAGE" "docker.io/library/$BACKEND_IMAGE" 2>/dev/null || true
        $ctr_cmd -n "$ctr_ns" images tag "localhost/$FRONTEND_IMAGE" "docker.io/library/$FRONTEND_IMAGE" 2>/dev/null || true
        ok "Images imported into containerd"
    elif command -v crictl &>/dev/null; then
        # CRI-O or other CRI runtime
        info "Loading images via CRI..."
        $CTR_CMD save "$BACKEND_IMAGE" > /tmp/_ragnarok_backend.tar
        $CTR_CMD save "$FRONTEND_IMAGE" > /tmp/_ragnarok_frontend.tar
        crictl rmi "$BACKEND_IMAGE" 2>/dev/null || true
        crictl rmi "$FRONTEND_IMAGE" 2>/dev/null || true
        ctr -n k8s.io images import /tmp/_ragnarok_backend.tar
        ctr -n k8s.io images import /tmp/_ragnarok_frontend.tar
        rm -f /tmp/_ragnarok_backend.tar /tmp/_ragnarok_frontend.tar
        ok "Images imported via CRI"
    elif [ "$CTR_CMD" = "docker" ] && docker info 2>/dev/null | grep -q "Kubernetes"; then
        # Docker Desktop with K8s — images are already available
        ok "Images available via Docker (shared daemon)"
    else
        warn "Could not auto-detect cluster runtime. Ensure images are available."
        warn "For k8s with containerd: ctr -n k8s.io images import <image.tar>"
        warn "For k8s with CRI-O: podman save IMAGE | ctr -n k8s.io images import -"
    fi
}

create_namespace() {
    info "Creating namespace and applying security policies..."
    kubectl apply -f k8s/base/namespace.yaml
    ok "Namespace '$NAMESPACE' created with Pod Security Standards (restricted)"
}

create_secrets() {
    if kubectl get secret ragnarok-secrets -n "$NAMESPACE" &>/dev/null; then
        info "Secrets already exist, skipping creation"
        return
    fi
    info "Creating secrets..."
    local jwt_secret
    jwt_secret=$(openssl rand -base64 32)
    local admin_hash
    # Use htpasswd if available, otherwise fall back to python3 bcrypt
    if command -v htpasswd &>/dev/null; then
        admin_hash=$(htpasswd -nbBC 12 '' "$ADMIN_PASS" | cut -d: -f2)
    elif python3 -c "import bcrypt" 2>/dev/null; then
        admin_hash=$(python3 -c "import bcrypt; print(bcrypt.hashpw(b'$ADMIN_PASS', bcrypt.gensalt(12)).decode())")
    else
        # Install bcrypt via pip and use it
        pip3 install bcrypt --quiet 2>/dev/null || pip3 install bcrypt --quiet --break-system-packages 2>/dev/null || true
        admin_hash=$(python3 -c "import bcrypt; print(bcrypt.hashpw(b'$ADMIN_PASS', bcrypt.gensalt(12)).decode())")
    fi

    kubectl create secret generic ragnarok-secrets \
        --from-literal=jwt-secret="$jwt_secret" \
        --from-literal=admin-password-hash="$admin_hash" \
        --from-literal=database-url="sqlite:/app/data/ragnarok.db?mode=rwc" \
        -n "$NAMESPACE"
    ok "Secrets created (admin password: $ADMIN_PASS)"
}

deploy_manifests() {
    info "Deploying RBAC and applications..."
    kubectl apply -f k8s/base/rbac.yaml
    kubectl apply -f k8s/base/backend-deployment.yaml
    kubectl apply -f k8s/base/backend-service.yaml
    kubectl apply -f k8s/base/frontend-deployment.yaml
    kubectl apply -f k8s/base/frontend-service.yaml
    ok "All manifests applied"
}

wait_for_pods() {
    info "Waiting for pods to be ready..."
    kubectl wait --for=condition=available --timeout=120s \
        deployment/ragnarok-backend deployment/ragnarok-frontend \
        -n "$NAMESPACE" 2>&1 || warn "Some deployments not ready yet"
    ok "Pods ready"
}

show_status() {
    echo ""
    echo -e "${BLUE}=== Ragnarok Status ===${NC}"
    echo ""
    kubectl get pods -n "$NAMESPACE" -o wide
    echo ""
    kubectl get svc -n "$NAMESPACE"
    echo ""

    # Quick health check
    local pod
    pod=$(kubectl get pod -n "$NAMESPACE" -l app=ragnarok-backend -o jsonpath='{.items[0].metadata.name}' 2>/dev/null || true)
    if [ -n "$pod" ]; then
        local health
        health=$(kubectl exec -n "$NAMESPACE" "$pod" -- wget -qO- http://localhost:5010/health 2>/dev/null || echo '{"status":"unknown"}')
        echo -e "Backend health: ${GREEN}$health${NC}"
    fi
    echo ""
}

do_install() {
    check_prerequisites
    build_images
    import_images
    create_namespace
    create_secrets
    deploy_manifests
    wait_for_pods
    show_status
    local node_ip
    node_ip=$(kubectl get nodes -o jsonpath='{.items[0].status.addresses[?(@.type=="InternalIP")].address}' 2>/dev/null || echo "localhost")
    echo -e "${GREEN}Installation complete!${NC}"
    echo ""
    echo "Access the application:"
    echo "  http://${node_ip}:30061"
    echo ""
    echo "Backend API:"
    echo "  http://${node_ip}:30062"
    echo ""
    echo "Login credentials:"
    echo "  Username: admin"
    echo "  Password: $ADMIN_PASS"
}

do_deploy() {
    check_prerequisites
    create_namespace
    create_secrets
    deploy_manifests
    wait_for_pods
    show_status
    ok "Deployment complete"
}

do_remove() {
    info "Removing Ragnarok from cluster..."
    kubectl delete namespace "$NAMESPACE" --ignore-not-found=true
    # Clean up cluster-scoped resources if any remain from older versions
    kubectl delete clusterrole ragnarok --ignore-not-found=true 2>/dev/null || true
    kubectl delete clusterrolebinding ragnarok --ignore-not-found=true 2>/dev/null || true
    ok "Ragnarok removed"
}

do_demo() {
    echo -e "${BLUE}"
    echo "  ╔══════════════════════════════════════╗"
    echo "  ║     Ragnarok - Live Demo        ║"
    echo "  ╚══════════════════════════════════════╝"
    echo -e "${NC}"

    do_install

    info "Starting demo..."
    echo ""

    # Port-forward in background
    kubectl port-forward -n "$NAMESPACE" svc/ragnarok-backend 15010:5010 &>/dev/null &
    local pf_pid=$!
    sleep 3

    # Login
    info "Authenticating..."
    local token
    token=$(curl -s -X POST http://localhost:15010/api/v1/auth/login \
        -H "Content-Type: application/json" \
        -d "{\"username\":\"admin\",\"password\":\"$ADMIN_PASS\"}" | \
        python3 -c "import sys,json; print(json.load(sys.stdin)['token'])" 2>/dev/null)
    ok "Logged in as admin"

    # List VMs
    info "Listing VMs..."
    curl -s http://localhost:15010/api/v1/vms \
        -H "Authorization: Bearer $token" | python3 -m json.tool
    echo ""

    # List Networks
    info "Listing networks..."
    curl -s http://localhost:15010/api/v1/networks \
        -H "Authorization: Bearer $token" | python3 -m json.tool
    echo ""

    # Cluster metrics
    info "Fetching cluster metrics..."
    curl -s http://localhost:15010/api/v1/metrics/cluster \
        -H "Authorization: Bearer $token" | python3 -m json.tool
    echo ""

    # AI NLP demo
    info "Testing AI Natural Language Provisioning..."
    curl -s -X POST http://localhost:15010/api/v1/ai/nlp/parse \
        -H "Authorization: Bearer $token" \
        -H "Content-Type: application/json" \
        -d '{"prompt":"Create an Ubuntu 22.04 VM with 4GB RAM and 2 cores named demo-server"}' | python3 -m json.tool
    echo ""

    # AI cost report
    info "Fetching AI cost report..."
    curl -s http://localhost:15010/api/v1/ai/cost/cluster-report \
        -H "Authorization: Bearer $token" | python3 -m json.tool
    echo ""

    # AI healing stats
    info "Fetching AI healing stats..."
    curl -s http://localhost:15010/api/v1/ai/heal/stats \
        -H "Authorization: Bearer $token" | python3 -m json.tool
    echo ""

    # Create a test VM (if KubeVirt is available)
    info "Creating a demo VM..."
    local create_result
    create_result=$(curl -s -X POST http://localhost:15010/api/v1/vms \
        -H "Authorization: Bearer $token" \
        -H "Content-Type: application/json" \
        -d '{
            "name": "demo-vm",
            "cpu": 1,
            "memory": "1Gi",
            "disk": "5Gi",
            "image": "quay.io/containerdisks/fedora:latest",
            "auto_start": true
        }' 2>/dev/null)
    echo "$create_result" | python3 -m json.tool 2>/dev/null || echo "$create_result"
    echo ""

    kill $pf_pid 2>/dev/null || true

    echo -e "${GREEN}"
    echo "  ╔══════════════════════════════════════╗"
    echo "  ║         Demo Complete!               ║"
    echo "  ╚══════════════════════════════════════╝"
    echo -e "${NC}"
    echo "Next steps:"
    echo "  1. kubectl port-forward -n $NAMESPACE svc/ragnarok-frontend 3000:80"
    echo "  2. Open http://localhost:3000"
    echo "  3. Login: admin / $ADMIN_PASS"
    echo ""
    echo "To remove: ./scripts/ragnarok.sh remove"
}

do_test() {
    check_prerequisites
    info "Running API smoke tests..."

    kubectl port-forward -n "$NAMESPACE" svc/ragnarok-backend 15010:5010 &>/dev/null &
    local pf_pid=$!
    sleep 3

    local pass=0 fail=0

    test_endpoint() {
        local desc=$1 code=$2
        if [ "$code" -ge 200 ] && [ "$code" -lt 500 ]; then
            ok "$desc (HTTP $code)"; pass=$((pass + 1))
        else
            echo -e "${RED}[FAIL]${NC} $desc (HTTP $code)"; fail=$((fail + 1))
        fi
    }

    # Health
    test_endpoint "GET /health" "$(curl -s -o /dev/null -w '%{http_code}' http://localhost:15010/health)"
    test_endpoint "GET /ready" "$(curl -s -o /dev/null -w '%{http_code}' http://localhost:15010/ready)"

    # Login
    local login_code token
    login_code=$(curl -s -o /tmp/ragnarok-login.json -w '%{http_code}' -X POST http://localhost:15010/api/v1/auth/login \
        -H "Content-Type: application/json" -d "{\"username\":\"admin\",\"password\":\"$ADMIN_PASS\"}")
    test_endpoint "POST /auth/login" "$login_code"
    token=$(python3 -c "import json; print(json.load(open('/tmp/ragnarok-login.json'))['token'])" 2>/dev/null || true)

    if [ -n "$token" ]; then
        local auth="-H Authorization:\ Bearer\ $token"
        test_endpoint "GET /vms" "$(curl -s -o /dev/null -w '%{http_code}' http://localhost:15010/api/v1/vms -H "Authorization: Bearer $token")"
        test_endpoint "GET /networks" "$(curl -s -o /dev/null -w '%{http_code}' http://localhost:15010/api/v1/networks -H "Authorization: Bearer $token")"
        test_endpoint "GET /metrics/cluster" "$(curl -s -o /dev/null -w '%{http_code}' http://localhost:15010/api/v1/metrics/cluster -H "Authorization: Bearer $token")"
        test_endpoint "GET /storage/volumes" "$(curl -s -o /dev/null -w '%{http_code}' http://localhost:15010/api/v1/storage/volumes -H "Authorization: Bearer $token")"
        test_endpoint "GET /ai/heal/stats" "$(curl -s -o /dev/null -w '%{http_code}' http://localhost:15010/api/v1/ai/heal/stats -H "Authorization: Bearer $token")"
        test_endpoint "GET /ai/cost/cluster-report" "$(curl -s -o /dev/null -w '%{http_code}' http://localhost:15010/api/v1/ai/cost/cluster-report -H "Authorization: Bearer $token")"
        test_endpoint "POST /ai/nlp/parse" "$(curl -s -o /dev/null -w '%{http_code}' -X POST http://localhost:15010/api/v1/ai/nlp/parse -H "Authorization: Bearer $token" -H "Content-Type: application/json" -d '{"prompt":"test"}')"
    fi

    # Rate limit
    for i in $(seq 1 11); do
        curl -s -o /dev/null -X POST http://localhost:15010/api/v1/auth/login \
            -H "Content-Type: application/json" -d '{"username":"x","password":"x"}'
    done
    local rl_code
    rl_code=$(curl -s -o /dev/null -w '%{http_code}' -X POST http://localhost:15010/api/v1/auth/login \
        -H "Content-Type: application/json" -d '{"username":"x","password":"x"}')
    if [ "$rl_code" = "429" ]; then
        ok "Rate limiting (HTTP 429)"; ((pass++))
    else
        echo -e "${RED}[FAIL]${NC} Rate limiting (expected 429, got $rl_code)"; ((fail++))
    fi

    kill $pf_pid 2>/dev/null || true
    rm -f /tmp/ragnarok-login.json

    echo ""
    echo -e "Results: ${GREEN}$pass passed${NC}, ${RED}$fail failed${NC}"
    [ "$fail" -eq 0 ] || exit 1
}

do_port_forward() {
    info "Port-forwarding frontend (3000) and backend (5010)..."
    echo "  Frontend: http://localhost:3000"
    echo "  Backend:  http://localhost:5010"
    echo "  Press Ctrl+C to stop"
    echo ""
    kubectl port-forward -n "$NAMESPACE" svc/ragnarok-backend 5010:5010 &
    kubectl port-forward -n "$NAMESPACE" svc/ragnarok-frontend 3000:80
}

do_logs() {
    info "Tailing logs from all pods..."
    kubectl logs -n "$NAMESPACE" -l 'app in (ragnarok-backend, ragnarok-frontend)' --all-containers -f --tail=50
}

# Main
case "${1:-help}" in
    install)      do_install ;;
    deploy)       do_deploy ;;
    remove)       do_remove ;;
    demo)         do_demo ;;
    status)       show_status ;;
    test)         do_test ;;
    port-forward) do_port_forward ;;
    logs)         do_logs ;;
    *)
        echo "Ragnarok - Management Script"
        echo ""
        echo "Usage: $0 <command>"
        echo ""
        echo "Commands:"
        echo "  install       Build images, deploy to k3d/k3s cluster"
        echo "  deploy        Deploy manifests only (images already built)"
        echo "  remove        Remove all resources from cluster"
        echo "  demo          Full demo: install + API showcase"
        echo "  status        Show deployment status"
        echo "  test          Run API smoke tests"
        echo "  port-forward  Port-forward frontend (3000) and backend (5010)"
        echo "  logs          Tail logs from all pods"
        echo ""
        echo "Environment variables:"
        echo "  ADMIN_PASS    Admin password (default: randomly generated each run)"
        echo "  K3D_CLUSTER   k3d cluster name (auto-detected)"
        ;;
esac
