#!/bin/bash
# KubeVM Studio Backend - Kubernetes Deployment Script

set -e

NAMESPACE="${NAMESPACE:-kubevm-studio}"
IMAGE="${IMAGE:-kubevm-studio:0.2.0}"
REPLICAS="${REPLICAS:-3}"
JWT_SECRET="${JWT_SECRET:-}"

echo "☸️  Deploying KubeVM Studio Backend to Kubernetes"
echo "Namespace: $NAMESPACE"
echo "Image: $IMAGE"
echo "Replicas: $REPLICAS"
echo ""

# Check kubectl
if ! command -v kubectl &> /dev/null; then
    echo "❌ kubectl not found. Please install kubectl."
    exit 1
fi

# Check cluster connectivity
echo "🔍 Checking Kubernetes cluster..."
if ! kubectl cluster-info &> /dev/null; then
    echo "❌ Cannot connect to Kubernetes cluster"
    exit 1
fi
echo "✅ Connected to cluster"
echo ""

# Generate JWT secret if not provided
if [ -z "$JWT_SECRET" ]; then
    echo "🔐 Generating JWT secret..."
    JWT_SECRET=$(openssl rand -base64 32)
    echo "Generated JWT_SECRET: $JWT_SECRET"
    echo "⚠️  Save this secret! You'll need it for future deployments."
    echo ""
fi

# Create deployment manifest
echo "📝 Creating deployment manifest..."
cat > /tmp/kubevm-studio-deployment.yaml << EOF
apiVersion: v1
kind: Namespace
metadata:
  name: $NAMESPACE

---
apiVersion: v1
kind: ServiceAccount
metadata:
  name: kubevm-studio
  namespace: $NAMESPACE

---
apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata:
  name: kubevm-studio
  namespace: $NAMESPACE
rules:
- apiGroups: ["kubevirt.io"]
  resources: ["virtualmachines", "virtualmachineinstances"]
  verbs: ["get", "list", "watch", "create", "update", "patch", "delete"]
- apiGroups: ["snapshot.kubevirt.io"]
  resources: ["virtualmachinesnapshots"]
  verbs: ["get", "list", "create", "delete"]
- apiGroups: ["subresources.kubevirt.io"]
  resources: ["virtualmachineinstances/vnc", "virtualmachineinstances/console", "virtualmachineinstances/pause", "virtualmachineinstances/unpause"]
  verbs: ["get", "update"]
- apiGroups: [""]
  resources: ["persistentvolumeclaims"]
  verbs: ["get", "list", "watch", "create", "update", "patch", "delete"]
- apiGroups: [""]
  resources: ["pods", "pods/log"]
  verbs: ["get", "list", "watch"]
- apiGroups: ["k8s.cni.cncf.io"]
  resources: ["network-attachment-definitions"]
  verbs: ["get", "list"]

---
apiVersion: rbac.authorization.k8s.io/v1
kind: RoleBinding
metadata:
  name: kubevm-studio
  namespace: $NAMESPACE
roleRef:
  apiGroup: rbac.authorization.k8s.io
  kind: Role
  name: kubevm-studio
subjects:
- kind: ServiceAccount
  name: kubevm-studio
  namespace: $NAMESPACE

---
apiVersion: v1
kind: Secret
metadata:
  name: kubevm-studio-secrets
  namespace: $NAMESPACE
type: Opaque
stringData:
  jwt-secret: "${JWT_SECRET}"

---
apiVersion: apps/v1
kind: Deployment
metadata:
  name: kubevm-studio-backend
  namespace: $NAMESPACE
  labels:
    app: kubevm-studio
    component: backend
spec:
  replicas: $REPLICAS
  selector:
    matchLabels:
      app: kubevm-studio
      component: backend
  template:
    metadata:
      labels:
        app: kubevm-studio
        component: backend
    spec:
      serviceAccountName: kubevm-studio
      containers:
      - name: backend
        image: $IMAGE
        imagePullPolicy: IfNotPresent
        ports:
        - name: http
          containerPort: 8080
          protocol: TCP
        env:
        - name: ENVIRONMENT
          value: "production"
        - name: PORT
          value: "8080"
        - name: JWT_SECRET
          valueFrom:
            secretKeyRef:
              name: kubevm-studio-secrets
              key: jwt-secret
        - name: PROMETHEUS_URL
          value: "http://prometheus-operated.monitoring:9090"
        - name: RUST_LOG
          value: "info,kubevm_studio_backend=debug"
        livenessProbe:
          httpGet:
            path: /health
            port: http
          initialDelaySeconds: 10
          periodSeconds: 30
          timeoutSeconds: 5
          failureThreshold: 3
        readinessProbe:
          httpGet:
            path: /ready
            port: http
          initialDelaySeconds: 5
          periodSeconds: 10
          timeoutSeconds: 3
          failureThreshold: 2
        resources:
          requests:
            cpu: 100m
            memory: 128Mi
          limits:
            cpu: 500m
            memory: 512Mi

---
apiVersion: v1
kind: Service
metadata:
  name: kubevm-studio-backend
  namespace: $NAMESPACE
  labels:
    app: kubevm-studio
    component: backend
spec:
  type: ClusterIP
  ports:
  - port: 8080
    targetPort: http
    protocol: TCP
    name: http
  selector:
    app: kubevm-studio
    component: backend
EOF

echo "✅ Deployment manifest created"
echo ""

# Apply the manifest
echo "🚀 Applying deployment to cluster..."
kubectl apply -f /tmp/kubevm-studio-deployment.yaml

echo ""
echo "⏳ Waiting for deployment to be ready..."
kubectl -n "$NAMESPACE" rollout status deployment/kubevm-studio-backend --timeout=300s

echo ""
echo "✅ Deployment successful!"
echo ""

# Show pod status
echo "📊 Pod status:"
kubectl -n "$NAMESPACE" get pods -l app=kubevm-studio

echo ""
echo "🔍 Service info:"
kubectl -n "$NAMESPACE" get svc kubevm-studio-backend

echo ""
echo "✅ Deployment complete!"
echo ""
echo "📝 Next steps:"
echo "   1. Port-forward to access locally:"
echo "      kubectl -n $NAMESPACE port-forward svc/kubevm-studio-backend 8080:8080"
echo ""
echo "   2. Test the deployment:"
echo "      curl http://localhost:8080/health"
echo ""
echo "   3. View logs:"
echo "      kubectl -n $NAMESPACE logs -l app=kubevm-studio --tail=50 -f"
echo ""
echo "   4. Scale the deployment:"
echo "      kubectl -n $NAMESPACE scale deployment/kubevm-studio-backend --replicas=5"
echo ""

# Clean up temp file
rm -f /tmp/kubevm-studio-deployment.yaml
