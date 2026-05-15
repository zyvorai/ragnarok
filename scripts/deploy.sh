#!/bin/bash
# Local / CI deploy: kubectl apply from this repo.
# Env: SKIP_NETWORK_POLICIES=true — skip k8s/base/network-policies.yaml (debug only).
#      APPLY_KUBEVIRT_EXTRAS=false — skip k8s/extras for ragnarok-vms (default: apply).
#      Same NetworkPolicy semantics as scripts/deploy-all-remote.sh (KubeVirt-safe default-deny).
set -e

ENVIRONMENT=${1:-dev}
NAMESPACE="ragnarok"

echo "🚀 Deploying Ragnarok to ${ENVIRONMENT} environment..."

# Create namespace
kubectl apply -f k8s/base/namespace.yaml

# Apply RBAC
echo "📝 Applying RBAC..."
kubectl apply -f k8s/base/rbac.yaml

# Verify secrets exist
echo "🔐 Checking secrets..."
if ! kubectl get secret ragnarok-secrets -n ${NAMESPACE} &>/dev/null; then
    echo "⚠️  Secret 'ragnarok-secrets' not found in namespace ${NAMESPACE}."
    echo "   Create it with:"
    echo "   kubectl create secret generic ragnarok-secrets \\"
    echo "     --from-literal=jwt-secret=\"\$(openssl rand -base64 32)\" \\"
    echo "     --from-literal=admin-password-hash=\"\$(htpasswd -nbBC 12 '' 'YOUR_PASSWORD' | cut -d: -f2)\" \\"
    echo "     -n ${NAMESPACE}"
    exit 1
fi
echo "✅ Secrets found"

# Apply network policies (KubeVirt-safe: default deny skips pods with kubevirt.io/domain)
if [ "${SKIP_NETWORK_POLICIES:-}" = "true" ]; then
    echo "⚠️  SKIP_NETWORK_POLICIES=true — skipping NetworkPolicies (not recommended in production)."
else
    echo "🔒 Applying network policies..."
    kubectl apply -f k8s/base/network-policies.yaml
fi

# Optional: allow-all policies for VM namespace (see k8s/extras/). Set APPLY_KUBEVIRT_EXTRAS=false to skip.
if [ "${APPLY_KUBEVIRT_EXTRAS:-true}" != "false" ]; then
    echo "📎 Applying KubeVirt VM namespace extras (ragnarok-vms)..."
    kubectl apply -f k8s/extras/kubevirt-vms-alltraffic-networkpolicy.yaml
    if kubectl get crd ciliumnetworkpolicies.cilium.io &>/dev/null; then
        kubectl apply -f k8s/extras/cilium-cnp-kubevirt-vms.yaml || echo "⚠️  Cilium CNP apply failed (non-fatal)"
    else
        echo "   (No ciliumnetworkpolicies.cilium.io CRD — skipping CiliumNetworkPolicy)"
    fi
else
    echo "⚠️  APPLY_KUBEVIRT_EXTRAS=false — skipping k8s/extras (VM namespace may need policies manually)."
fi

# Cilium / KubeVirt hints (policies are standard NetworkPolicy; Cilium enforces them)
echo ""
echo "📡 Networking (Cilium + KubeVirt):"
echo "   • Ragnarok NetworkPolicies apply only to namespace ${NAMESPACE}; virt-launcher pods are excluded from default-deny."
echo "   • Run VMs in namespace ragnarok-vms (privileged PSS) — see k8s/base/namespace.yaml — and set backend DEFAULT_NAMESPACE accordingly."
echo "   • With Cilium, ensure kube-proxy / BPF programs match your platform (see Cilium + KubeVirt docs for live migration if needed)."
echo ""

# Build and push images (if needed)
if [ "$BUILD_IMAGES" = "true" ]; then
    echo "🏗️  Building Docker images..."

    IMAGE_TAG="${IMAGE_TAG:-0.2.0}"

    # Backend
    docker build -t "ragnarok-backend:${IMAGE_TAG}" ./backend || { echo "Backend build failed"; exit 1; }

    # Frontend
    docker build -t "ragnarok-frontend:${IMAGE_TAG}" ./frontend || { echo "Frontend build failed"; exit 1; }

    # If using a registry, push images
    if [ -n "$DOCKER_REGISTRY" ]; then
        docker tag "ragnarok-backend:${IMAGE_TAG}" "${DOCKER_REGISTRY}/ragnarok-backend:${IMAGE_TAG}"
        docker tag "ragnarok-frontend:${IMAGE_TAG}" "${DOCKER_REGISTRY}/ragnarok-frontend:${IMAGE_TAG}"

        docker push "${DOCKER_REGISTRY}/ragnarok-backend:${IMAGE_TAG}"
        docker push "${DOCKER_REGISTRY}/ragnarok-frontend:${IMAGE_TAG}"
    fi
fi

# Deploy backend
echo "🔧 Deploying backend..."
kubectl apply -f k8s/base/backend-deployment.yaml
kubectl apply -f k8s/base/backend-service.yaml

# Deploy frontend
echo "🎨 Deploying frontend..."
kubectl apply -f k8s/base/frontend-deployment.yaml
kubectl apply -f k8s/base/frontend-service.yaml

# Deploy ingress
if [ -f "k8s/overlays/${ENVIRONMENT}/ingress.yaml" ]; then
    echo "🌐 Deploying ingress..."
    kubectl apply -f k8s/overlays/${ENVIRONMENT}/ingress.yaml
else
    kubectl apply -f k8s/base/ingress.yaml
fi

# Wait for deployments
echo "⏳ Waiting for deployments to be ready..."
kubectl wait --for=condition=available --timeout=300s \
    deployment/ragnarok-backend deployment/ragnarok-frontend \
    -n ${NAMESPACE}

echo "✅ Deployment complete!"
echo ""
echo "📊 Status:"
kubectl get pods -n ${NAMESPACE}
echo ""
echo "🔗 Access the application:"
echo "   kubectl port-forward -n ${NAMESPACE} svc/ragnarok-frontend 3000:80  # port 80 → container 5010"
echo "   http://localhost:3000"
