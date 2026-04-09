#!/bin/bash
set -e

ENVIRONMENT=${1:-dev}
NAMESPACE="kubevm-studio"

echo "🚀 Deploying KubeVM Studio to ${ENVIRONMENT} environment..."

# Create namespace
kubectl apply -f k8s/base/namespace.yaml

# Apply RBAC
echo "📝 Applying RBAC..."
kubectl apply -f k8s/base/rbac.yaml

# Verify secrets exist
echo "🔐 Checking secrets..."
if ! kubectl get secret kubevm-secrets -n ${NAMESPACE} &>/dev/null; then
    echo "⚠️  Secret 'kubevm-secrets' not found in namespace ${NAMESPACE}."
    echo "   Create it with:"
    echo "   kubectl create secret generic kubevm-secrets \\"
    echo "     --from-literal=jwt-secret=\"\$(openssl rand -base64 32)\" \\"
    echo "     --from-literal=admin-password-hash=\"\$(htpasswd -nbBC 12 '' 'YOUR_PASSWORD' | cut -d: -f2)\" \\"
    echo "     -n ${NAMESPACE}"
    exit 1
fi
echo "✅ Secrets found"

# Apply network policies
echo "🔒 Applying network policies..."
kubectl apply -f k8s/base/network-policies.yaml

# Build and push images (if needed)
if [ "$BUILD_IMAGES" = "true" ]; then
    echo "🏗️  Building Docker images..."

    IMAGE_TAG="${IMAGE_TAG:-0.2.0}"

    # Backend
    docker build -t "kubevm-studio-backend:${IMAGE_TAG}" ./backend || { echo "Backend build failed"; exit 1; }

    # Frontend
    docker build -t "kubevm-studio-frontend:${IMAGE_TAG}" ./frontend || { echo "Frontend build failed"; exit 1; }

    # If using a registry, push images
    if [ -n "$DOCKER_REGISTRY" ]; then
        docker tag "kubevm-studio-backend:${IMAGE_TAG}" "${DOCKER_REGISTRY}/kubevm-studio-backend:${IMAGE_TAG}"
        docker tag "kubevm-studio-frontend:${IMAGE_TAG}" "${DOCKER_REGISTRY}/kubevm-studio-frontend:${IMAGE_TAG}"

        docker push "${DOCKER_REGISTRY}/kubevm-studio-backend:${IMAGE_TAG}"
        docker push "${DOCKER_REGISTRY}/kubevm-studio-frontend:${IMAGE_TAG}"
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
    deployment/kubevm-backend deployment/kubevm-frontend \
    -n ${NAMESPACE}

echo "✅ Deployment complete!"
echo ""
echo "📊 Status:"
kubectl get pods -n ${NAMESPACE}
echo ""
echo "🔗 Access the application:"
echo "   kubectl port-forward -n ${NAMESPACE} svc/kubevm-frontend 3000:80  # port 80 → container 8080"
echo "   http://localhost:3000"
