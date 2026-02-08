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

# Apply secrets (make sure to create this from secrets.yaml.example)
if [ -f "k8s/base/secrets.yaml" ]; then
    echo "🔐 Applying secrets..."
    kubectl apply -f k8s/base/secrets.yaml
else
    echo "⚠️  Warning: k8s/base/secrets.yaml not found. Please create it from secrets.yaml.example"
fi

# Build and push images (if needed)
if [ "$BUILD_IMAGES" = "true" ]; then
    echo "🏗️  Building Docker images..."

    # Backend
    docker build -t kubevm-studio-backend:latest ./backend

    # Frontend
    docker build -t kubevm-studio-frontend:latest ./frontend

    # If using a registry, push images
    if [ -n "$DOCKER_REGISTRY" ]; then
        docker tag kubevm-studio-backend:latest ${DOCKER_REGISTRY}/kubevm-studio-backend:latest
        docker tag kubevm-studio-frontend:latest ${DOCKER_REGISTRY}/kubevm-studio-frontend:latest

        docker push ${DOCKER_REGISTRY}/kubevm-studio-backend:latest
        docker push ${DOCKER_REGISTRY}/kubevm-studio-frontend:latest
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
echo "   kubectl port-forward -n ${NAMESPACE} svc/kubevm-frontend 3000:80"
echo "   http://localhost:3000"
