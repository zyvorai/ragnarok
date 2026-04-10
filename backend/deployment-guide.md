# KubeVM Studio Backend - Production Deployment Guide

## Quick Deploy

### 1. Binary Deployment (Fastest)

```bash
# Copy binary to server
scp target/release/kubevm-studio-backend server:/usr/local/bin/

# Create systemd service
sudo tee /etc/systemd/system/kubevm-studio.service << 'SERVICE'
[Unit]
Description=KubeVM Studio Backend
After=network.target

[Service]
Type=simple
User=kubevm
Group=kubevm
WorkingDirectory=/opt/kubevm-studio
ExecStart=/usr/local/bin/kubevm-studio-backend
Environment=ENVIRONMENT=production
Environment=PORT=8080
Environment=JWT_SECRET=change-this-secret
Environment=PROMETHEUS_URL=http://prometheus.monitoring:9090
Environment=RUST_LOG=info,kubevm_studio_backend=debug
Restart=always
RestartSec=10

[Install]
WantedBy=multi-user.target
SERVICE

# Start service
sudo systemctl daemon-reload
sudo systemctl enable kubevm-studio
sudo systemctl start kubevm-studio
sudo systemctl status kubevm-studio
```

### 2. Docker Deployment

```dockerfile
# Dockerfile
FROM scratch
COPY target/release/kubevm-studio-backend /app
EXPOSE 8080
ENTRYPOINT ["/app"]
```

```bash
# Build
docker build -t kubevm-studio:1.0.0 .

# Run
docker run -d \
  --name kubevm-studio \
  -p 8080:8080 \
  -e ENVIRONMENT=production \
  -e JWT_SECRET=your-secret-key \
  -e PROMETHEUS_URL=http://prometheus:9090 \
  -v ~/.kube/config:/root/.kube/config:ro \
  kubevm-studio:1.0.0
```

### 3. Kubernetes Deployment

```yaml
# deployment.yaml
apiVersion: v1
kind: Namespace
metadata:
  name: kubevm-studio

---
apiVersion: v1
kind: ServiceAccount
metadata:
  name: kubevm-studio
  namespace: kubevm-studio

---
apiVersion: rbac.authorization.k8s.io/v1
kind: ClusterRole
metadata:
  name: kubevm-studio
rules:
- apiGroups: ["kubevirt.io"]
  resources: ["virtualmachines", "virtualmachineinstances"]
  verbs: ["get", "list", "watch", "create", "update", "patch", "delete"]
- apiGroups: ["kubevirt.io"]
  resources: ["virtualmachineinstancemigrations"]
  verbs: ["get", "list", "watch", "create", "update", "patch", "delete"]
- apiGroups: ["snapshot.kubevirt.io"]
  resources: ["virtualmachinesnapshots"]
  verbs: ["get", "list", "create", "delete"]
- apiGroups: ["subresources.kubevirt.io"]
  resources: ["virtualmachineinstances/vnc", "virtualmachineinstances/console", "virtualmachineinstances/guestosinfo", "virtualmachineinstances/filesystemlist", "virtualmachineinstances/userlist"]
  verbs: ["get"]
- apiGroups: [""]
  resources: ["persistentvolumeclaims", "namespaces"]
  verbs: ["get", "list", "watch"]
- apiGroups: [""]
  resources: ["events"]
  verbs: ["get", "list", "watch"]
- apiGroups: [""]
  resources: ["pods", "nodes"]
  verbs: ["get", "list", "watch"]
- apiGroups: ["storage.k8s.io"]
  resources: ["storageclasses"]
  verbs: ["get", "list", "watch"]

---
apiVersion: rbac.authorization.k8s.io/v1
kind: ClusterRoleBinding
metadata:
  name: kubevm-studio
roleRef:
  apiGroup: rbac.authorization.k8s.io
  kind: ClusterRole
  name: kubevm-studio
subjects:
- kind: ServiceAccount
  name: kubevm-studio
  namespace: kubevm-studio

---
apiVersion: v1
kind: Secret
metadata:
  name: kubevm-studio-secrets
  namespace: kubevm-studio
type: Opaque
stringData:
  jwt-secret: "change-this-to-a-secure-random-string"

---
apiVersion: apps/v1
kind: Deployment
metadata:
  name: kubevm-studio-backend
  namespace: kubevm-studio
  labels:
    app: kubevm-studio
    component: backend
spec:
  replicas: 3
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
        image: kubevm-studio:1.0.0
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
        readinessProbe:
          httpGet:
            path: /ready
            port: http
          initialDelaySeconds: 5
          periodSeconds: 10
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
  namespace: kubevm-studio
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

---
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: kubevm-studio
  namespace: kubevm-studio
  annotations:
    cert-manager.io/cluster-issuer: "letsencrypt-prod"
    nginx.ingress.kubernetes.io/proxy-body-size: "0"
    nginx.ingress.kubernetes.io/websocket-services: "kubevm-studio-backend"
spec:
  ingressClassName: nginx
  tls:
  - hosts:
    - kubevm.example.com
    secretName: kubevm-studio-tls
  rules:
  - host: kubevm.example.com
    http:
      paths:
      - path: /api
        pathType: Prefix
        backend:
          service:
            name: kubevm-studio-backend
            port:
              name: http
      - path: /health
        pathType: Prefix
        backend:
          service:
            name: kubevm-studio-backend
            port:
              name: http
```

```bash
# Deploy to Kubernetes
kubectl apply -f deployment.yaml

# Check status
kubectl -n kubevm-studio get pods
kubectl -n kubevm-studio logs -l app=kubevm-studio

# Test the deployment
kubectl -n kubevm-studio port-forward svc/kubevm-studio-backend 8080:8080
curl http://localhost:8080/health
```

## Environment Variables

| Variable | Required | Default | Description |
|----------|----------|---------|-------------|
| `ENVIRONMENT` | No | `development` | Environment name (development/staging/production) |
| `PORT` | No | `8080` | HTTP server port |
| `JWT_SECRET` | **Yes** | dev-secret | Secret key for JWT signing (CHANGE IN PRODUCTION!) |
| `PROMETHEUS_URL` | No | `http://prometheus-operated.monitoring:9090` | Prometheus server URL |
| `DATABASE_URL` | No | - | PostgreSQL connection string (optional) |
| `RUST_LOG` | No | `info` | Log level (trace/debug/info/warn/error) |
| `KUBE_CONFIG_PATH` | No | Auto-detect | Path to kubeconfig file |

## Security Considerations

### 1. JWT Secret
```bash
# Generate a secure JWT secret
openssl rand -base64 32
# Use this as JWT_SECRET
```

### 2. RBAC Permissions
The service account needs these permissions:
- VirtualMachine: CRUD operations
- VirtualMachineInstance: Read + console access
- VirtualMachineInstanceMigration: Full CRUD (live migration)
- VirtualMachineSnapshot: Create/Delete
- PersistentVolumeClaim: Read
- StorageClasses: Read (storage intelligence)
- Events: Read (state intelligence, root cause analysis, incident detection)
- Pods: Read (virt-launcher details, topology, dev mode)
- Nodes: Read (topology, capacity planning, incident detection)
- Namespaces: Read

### 3. Network Security
```yaml
# NetworkPolicy example
apiVersion: networking.k8s.io/v1
kind: NetworkPolicy
metadata:
  name: kubevm-studio-backend
  namespace: kubevm-studio
spec:
  podSelector:
    matchLabels:
      app: kubevm-studio
  policyTypes:
  - Ingress
  - Egress
  ingress:
  - from:
    - namespaceSelector:
        matchLabels:
          name: ingress-nginx
    ports:
    - protocol: TCP
      port: 8080
  egress:
  - to:
    - namespaceSelector: {}
    ports:
    - protocol: TCP
      port: 443  # Kubernetes API
    - protocol: TCP
      port: 9090  # Prometheus
```

## Health Checks

### Endpoints
- `GET /health` - Basic liveness check
- `GET /ready` - Readiness with Kubernetes API check

### Kubernetes Probes
```yaml
livenessProbe:
  httpGet:
    path: /health
    port: 8080
  initialDelaySeconds: 10
  periodSeconds: 30
  timeoutSeconds: 5
  failureThreshold: 3

readinessProbe:
  httpGet:
    path: /ready
    port: 8080
  initialDelaySeconds: 5
  periodSeconds: 10
  timeoutSeconds: 3
  failureThreshold: 2
```

## Monitoring

### Prometheus ServiceMonitor
```yaml
apiVersion: monitoring.coreos.com/v1
kind: ServiceMonitor
metadata:
  name: kubevm-studio
  namespace: kubevm-studio
spec:
  selector:
    matchLabels:
      app: kubevm-studio
  endpoints:
  - port: http
    path: /metrics
    interval: 30s
```

### Key Metrics to Monitor
- Request latency (p50, p95, p99)
- Request rate (requests/second)
- Error rate (4xx, 5xx responses)
- Active WebSocket connections
- Kubernetes API call latency
- Memory usage
- CPU usage

## Scaling

### Horizontal Pod Autoscaler
```yaml
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: kubevm-studio-backend
  namespace: kubevm-studio
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: kubevm-studio-backend
  minReplicas: 3
  maxReplicas: 10
  metrics:
  - type: Resource
    resource:
      name: cpu
      target:
        type: Utilization
        averageUtilization: 70
  - type: Resource
    resource:
      name: memory
      target:
        type: Utilization
        averageUtilization: 80
```

## Troubleshooting

### Check Logs
```bash
# Kubernetes
kubectl -n kubevm-studio logs -l app=kubevm-studio --tail=100 -f

# Systemd
sudo journalctl -u kubevm-studio -f

# Docker
docker logs -f kubevm-studio
```

### Common Issues

#### 1. Cannot connect to Kubernetes API
```bash
# Check service account permissions
kubectl auth can-i get virtualmachines --as=system:serviceaccount:kubevm-studio:kubevm-studio

# Check kubeconfig
kubectl config view
```

#### 2. Prometheus metrics not working
```bash
# Test Prometheus connection
curl http://prometheus-operated.monitoring:9090/api/v1/query?query=up

# Check network connectivity
kubectl -n kubevm-studio exec -it <pod> -- wget -O- http://prometheus-operated.monitoring:9090/api/v1/status/config
```

#### 3. Authentication failing
```bash
# Test JWT generation
curl -X POST http://localhost:8080/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"admin","password":"admin"}'

# Verify JWT_SECRET is set correctly
kubectl -n kubevm-studio get secret kubevm-studio-secrets -o yaml
```

## Performance Tuning

### 1. Resource Limits
```yaml
resources:
  requests:
    cpu: 200m      # Minimum guaranteed
    memory: 256Mi
  limits:
    cpu: 1000m     # Maximum allowed
    memory: 1Gi
```

### 2. Connection Pool
Set `DATABASE_URL` with pool parameters:
```
postgresql://user:pass@host/db?pool_size=20&max_lifetime=1800
```

### 3. Logging Level
Production: `RUST_LOG=info,kubevm_studio_backend=info`
Debug: `RUST_LOG=debug,kubevm_studio_backend=trace`

## Backup & Disaster Recovery

### Database Backup (if using PostgreSQL)
```bash
# Backup
pg_dump -h localhost -U kubevm kubevm > backup.sql

# Restore
psql -h localhost -U kubevm kubevm < backup.sql
```

### Configuration Backup
```bash
# Export secrets
kubectl -n kubevm-studio get secret kubevm-studio-secrets -o yaml > secrets-backup.yaml

# Export deployment
kubectl -n kubevm-studio get deployment kubevm-studio-backend -o yaml > deployment-backup.yaml
```

## Updates & Upgrades

### Rolling Update
```bash
# Build new version
cargo build --release

# Build Docker image
docker build -t kubevm-studio:1.1.0 .

# Update Kubernetes deployment
kubectl -n kubevm-studio set image deployment/kubevm-studio-backend \
  backend=kubevm-studio:1.1.0

# Monitor rollout
kubectl -n kubevm-studio rollout status deployment/kubevm-studio-backend
```

### Rollback
```bash
# Rollback to previous version
kubectl -n kubevm-studio rollout undo deployment/kubevm-studio-backend

# Rollback to specific revision
kubectl -n kubevm-studio rollout undo deployment/kubevm-studio-backend --to-revision=2
```

## Production Checklist

- [ ] Change JWT_SECRET from default
- [ ] Configure HTTPS/TLS
- [ ] Set up monitoring and alerts
- [ ] Configure log aggregation
- [ ] Set resource limits
- [ ] Enable RBAC
- [ ] Configure NetworkPolicy
- [ ] Set up backup strategy
- [ ] Document runbooks
- [ ] Load testing completed
- [ ] Security audit completed
- [ ] Set up CI/CD pipeline

## Plugin System

KubeVM Studio v0.3.0 includes an extensible plugin system. Plugins are managed via the REST API and stored in an in-memory registry.

### Managing Plugins
```bash
# List registered plugins
curl http://localhost:8080/api/v1/plugins \
  -H "Authorization: Bearer $TOKEN"

# Register a new plugin
curl -X POST http://localhost:8080/api/v1/plugins \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "id": "custom-metrics",
    "name": "Custom Metrics Provider",
    "version": "1.0.0",
    "description": "Custom metrics collection plugin",
    "enabled": true
  }'

# Toggle plugin enabled/disabled
curl -X POST http://localhost:8080/api/v1/plugins/custom-metrics/toggle \
  -H "Authorization: Bearer $TOKEN"

# Unregister a plugin
curl -X DELETE http://localhost:8080/api/v1/plugins/custom-metrics \
  -H "Authorization: Bearer $TOKEN"
```

### Notes
- Plugins are stored in-memory and do not persist across restarts
- Built-in providers are registered automatically on startup
- Plugin state can be managed dynamically via the API

## New RBAC Requirements (v0.3.0)

The following additional RBAC permissions are required for the new features:

| Resource | Verbs | Used By |
|----------|-------|---------|
| `events` | get, list, watch | State Intelligence, Root Cause, Incidents |
| `pods` | get, list, watch | Dev Mode, Topology, State Intelligence |
| `nodes` | get, list, watch | Topology, Capacity Planning, Incidents |
| `storageclasses` | get, list, watch | Storage Intelligence |
| `virtualmachineinstancemigrations` | full CRUD | Live Migration |
| Guest agent subresources | get | Guest Agent Insights |

## Support

For issues and questions:
- GitHub Issues: https://github.com/ssahani/kubevm-studio/issues
- Documentation: docs/ directory
- Logs: Check application logs for errors

