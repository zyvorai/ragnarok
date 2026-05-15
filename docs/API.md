
# Ragnarok API Documentation

Base URL: `http://localhost:5010/api/v1`

## Authentication

JWT Bearer tokens are required for all endpoints except `/auth/login` and `/auth/refresh`.

**HTTP requests:**
```
Authorization: Bearer <token>
```

**WebSocket connections** (browsers cannot set custom headers on upgrade):
```
ws://host/api/v1/vms/{id}/console?type=serial&token=<jwt_token>
```

## Virtual Machines

### List VMs

```http
GET /vms?page=1&per_page=50
```

All list endpoints support pagination via `page` and `per_page` query parameters. Defaults: `page=1`, `per_page=50` (max 200).

**Response:**
```json
{
  "items": [
    {
      "id": "vm-1",
      "name": "ubuntu-dev",
      "namespace": "default",
      "status": "running",
      "cpu": 2,
      "memory": "4Gi",
      "disk": "20Gi",
      "ip_address": "10.244.0.5",
      "node": "worker-1",
      "image": "ubuntu:22.04",
      "created_at": "2024-01-15T10:30:00Z",
      "updated_at": "2024-01-15T10:30:00Z"
    }
  ],
  "total": 1,
  "page": 1,
  "per_page": 50,
  "total_pages": 1
}
```

### Get VM

```http
GET /vms/{id}
```

### Create VM

```http
POST /vms
Content-Type: application/json

{
  "name": "my-vm",
  "namespace": "default",
  "cpu": 2,
  "memory": "4Gi",
  "disk": "20Gi",
  "image": "ubuntu:22.04",
  "network": "default",
  "auto_start": true,
  "template_id": "optional-template-id-from-get-templates",
  "labels": { "env": "dev" }
}
```

- **`template_id`**: When present, the server loads the matching `vm_templates` row and applies CPU, memory, disk, image, `source_type`, `auto_start`, network (template wins when set), merged/deduplicated `ssh_keys`, and merged `labels` (request keys override template keys on collision). The field is cleared before persistence.
- **`labels`**: Optional JSON object merged into VM `metadata.labels` (string/number/bool values). Meaningful when not using a template, or to override template label keys.

### Start VM

```http
POST /vms/{id}/start
```

### Stop VM

```http
POST /vms/{id}/stop
Content-Type: application/json

{
  "force": false
}
```

### Restart VM

```http
POST /vms/{id}/restart
```

### Delete VM (Admin only)

```http
DELETE /vms/{id}
```

Requires Admin role. Returns 403 for Developer/Viewer roles.

### Snapshot VM

```http
POST /vms/{id}/snapshot
Content-Type: application/json

{
  "name": "snapshot-1",
  "description": "Before upgrade"
}
```

### Clone VM

```http
POST /vms/{id}/clone
Content-Type: application/json

{
  "name": "cloned-vm",
  "namespace": "default"
}
```

## Networks

### List Networks

```http
GET /networks
```

### Attach Network

```http
POST /vms/{id}/networks
Content-Type: application/json

{
  "network_name": "cilium-network",
  "interface_name": "eth1"
}
```

## Storage

### List Volumes

```http
GET /storage/volumes
```

### Attach Volume

```http
POST /vms/{id}/volumes
Content-Type: application/json

{
  "volume_name": "data-disk",
  "mount_path": "/mnt/data"
}
```

## Metrics

### Get VM Metrics

```http
GET /vms/{id}/metrics?start=2024-01-15T00:00:00Z&end=2024-01-15T23:59:59Z
```

**Response:**
```json
{
  "vm_id": "vm-1",
  "cpu_usage_percent": 45.2,
  "memory_usage_bytes": 3221225472,
  "memory_total_bytes": 4294967296,
  "disk_read_bytes": 1048576000,
  "disk_write_bytes": 524288000,
  "network_rx_bytes": 104857600,
  "network_tx_bytes": 52428800,
  "timestamp": "2024-01-15T12:00:00Z"
}
```

### Get Cluster Metrics

```http
GET /metrics/cluster
```

**Response:**
```json
{
  "total_vms": 15,
  "running_vms": 12,
  "total_cpu_cores": 64,
  "total_memory_gb": 256,
  "cpu_usage_percent": 42.5,
  "memory_usage_percent": 67.8,
  "timestamp": "2024-01-15T12:00:00Z"
}
```

## Console

### WebSocket Console

```
WS /vms/{id}/console
```

Establishes a WebSocket connection for VM console access.

## Authentication

### Login

```http
POST /auth/login
Content-Type: application/json

{
  "username": "admin",
  "password": "password"
}
```

**Response:**
```json
{
  "token": "eyJ0eXAiOiJKV1QiLCJhbGc...",
  "refresh_token": "abc123...",
  "user": {
    "id": "user-1",
    "username": "admin",
    "email": "admin@example.com",
    "role": "admin",
    "created_at": "2024-01-01T00:00:00Z"
  }
}
```

### Refresh Token

```http
POST /auth/refresh
Content-Type: application/json

{
  "refresh_token": "abc123..."
}
```

## State Intelligence

### Get VM State Analysis

```http
GET /vms/{id}/state
```

Returns full state analysis including events, pod conditions, and node conditions.

**Response:**
```json
{
  "vm_name": "ubuntu-dev",
  "state": "Running",
  "reason": "VM is healthy and running normally",
  "events": [
    {
      "type": "Normal",
      "reason": "Started",
      "message": "VirtualMachineInstance started",
      "timestamp": "2024-01-15T10:30:00Z"
    }
  ],
  "pod_conditions": [
    {
      "type": "Ready",
      "status": "True"
    }
  ],
  "node_conditions": [
    {
      "type": "Ready",
      "status": "True"
    }
  ],
  "recommendations": []
}
```

### Get Root Cause Analysis

```http
GET /vms/{id}/root-cause
```

Performs root cause analysis with event chain reconstruction and recommendations.

**Response:**
```json
{
  "vm_name": "ubuntu-dev",
  "root_cause": "OOMKilled: Container exceeded memory limit",
  "confidence": 0.92,
  "event_chain": [
    {
      "timestamp": "2024-01-15T10:25:00Z",
      "event": "Memory usage exceeded 95%"
    },
    {
      "timestamp": "2024-01-15T10:30:00Z",
      "event": "OOMKilled by kubelet"
    }
  ],
  "recommendations": [
    "Increase memory limit to 8Gi",
    "Enable memory balloon driver",
    "Review application memory usage"
  ]
}
```

## Change Tracking & Drift

### Get Change History

```http
GET /vms/{id}/changes
```

Returns annotation-based change history timeline.

**Response:**
```json
{
  "vm_name": "ubuntu-dev",
  "changes": [
    {
      "timestamp": "2024-01-15T10:00:00Z",
      "field": "spec.template.spec.domain.resources.requests.memory",
      "old_value": "2Gi",
      "new_value": "4Gi",
      "user": "admin"
    }
  ]
}
```

### Get Drift Detection

```http
GET /vms/{id}/drift
```

Detects drift from baseline configuration.

**Response:**
```json
{
  "vm_name": "ubuntu-dev",
  "has_drift": true,
  "drifted_fields": [
    {
      "field": "cpu",
      "baseline_value": "2",
      "current_value": "4"
    }
  ],
  "baseline_timestamp": "2024-01-10T00:00:00Z"
}
```

### Set Baseline

```http
POST /vms/{id}/baseline
```

Sets the current configuration as the drift detection baseline.

**Response:**
```json
{
  "vm_name": "ubuntu-dev",
  "baseline_set": true,
  "timestamp": "2024-01-15T12:00:00Z"
}
```

## Topology

### Get VM Topology

```http
GET /vms/{id}/topology
```

Returns the VM relationship graph (pod, node, volumes, networks).

**Response:**
```json
{
  "vm_name": "ubuntu-dev",
  "nodes": [
    {"id": "vm-ubuntu-dev", "type": "vm", "label": "ubuntu-dev"},
    {"id": "pod-virt-launcher-ubuntu-dev", "type": "pod", "label": "virt-launcher-ubuntu-dev"},
    {"id": "node-worker-1", "type": "node", "label": "worker-1"}
  ],
  "edges": [
    {"from": "vm-ubuntu-dev", "to": "pod-virt-launcher-ubuntu-dev", "relation": "runs_as"},
    {"from": "pod-virt-launcher-ubuntu-dev", "to": "node-worker-1", "relation": "scheduled_on"}
  ]
}
```

### Get Cluster Topology

```http
GET /topology
```

Returns cluster-wide topology graph for all VMs.

## Live Migration

### Trigger Migration

```http
POST /vms/{id}/migrate
Content-Type: application/json

{
  "target_node": "worker-2"
}
```

**Response:**
```json
{
  "migration_name": "migration-ubuntu-dev-1705312800",
  "vm_name": "ubuntu-dev",
  "status": "Pending",
  "created_at": "2024-01-15T12:00:00Z"
}
```

### List Migrations

```http
GET /migrations
```

**Response:**
```json
{
  "migrations": [
    {
      "name": "migration-ubuntu-dev-1705312800",
      "vm_name": "ubuntu-dev",
      "phase": "Succeeded",
      "source_node": "worker-1",
      "target_node": "worker-2",
      "created_at": "2024-01-15T12:00:00Z",
      "completed_at": "2024-01-15T12:01:30Z"
    }
  ]
}
```

### Get Migration Detail

```http
GET /migrations/{name}
```

Returns detailed migration information including phase history and metrics.

### Cancel Migration

```http
DELETE /migrations/{name}
```

Cancels an in-progress migration.

## Security & Compliance

### Per-VM Security Scan

```http
GET /vms/{id}/security
```

**Response:**
```json
{
  "vm_name": "ubuntu-dev",
  "score": 78,
  "grade": "C",
  "findings": [
    {
      "severity": "high",
      "category": "resource_limits",
      "message": "No CPU limit set",
      "recommendation": "Set CPU limits to prevent noisy neighbor issues"
    },
    {
      "severity": "medium",
      "category": "network",
      "message": "VM accessible from all namespaces",
      "recommendation": "Apply NetworkPolicy to restrict access"
    }
  ]
}
```

### Cluster Security Report

```http
GET /security/report
```

Returns aggregated security report across all VMs.

**Response:**
```json
{
  "total_vms": 15,
  "average_score": 72,
  "critical_findings": 3,
  "high_findings": 8,
  "medium_findings": 12,
  "low_findings": 20,
  "top_issues": [
    "Missing resource limits (8 VMs)",
    "No NetworkPolicy applied (5 VMs)"
  ]
}
```

## Dev Mode

### Get VM YAML

```http
GET /vms/{id}/yaml
```

Returns the raw KubeVirt YAML spec for the VM.

**Response:**
```yaml
apiVersion: kubevirt.io/v1
kind: VirtualMachine
metadata:
  name: ubuntu-dev
  namespace: default
spec:
  running: true
  template:
    spec:
      domain:
        resources:
          requests:
            memory: 4Gi
            cpu: "2"
```

### Get Virt-Launcher Pod

```http
GET /vms/{id}/pod
```

Returns details of the virt-launcher pod running the VM.

**Response:**
```json
{
  "pod_name": "virt-launcher-ubuntu-dev-abc123",
  "namespace": "default",
  "node": "worker-1",
  "status": "Running",
  "ip": "10.244.0.5",
  "containers": [
    {
      "name": "compute",
      "image": "registry.kubevirt.io/virt-launcher:v1.1.0",
      "state": "Running",
      "resources": {
        "requests": {"cpu": "100m", "memory": "256Mi"},
        "limits": {"cpu": "2", "memory": "4Gi"}
      }
    }
  ],
  "volumes": ["cloudinit", "rootdisk"]
}
```

## Guest Agent

### Get Guest Info

```http
GET /vms/{id}/guest
```

Returns guest OS information from the QEMU guest agent.

**Response:**
```json
{
  "vm_name": "ubuntu-dev",
  "os": {
    "name": "Ubuntu",
    "version": "22.04",
    "kernel": "5.15.0-91-generic"
  },
  "hostname": "ubuntu-dev",
  "filesystems": [
    {
      "mount_point": "/",
      "filesystem_type": "ext4",
      "total_bytes": 21474836480,
      "used_bytes": 5368709120
    }
  ],
  "users": [
    {"name": "root", "login_time": "2024-01-15T10:30:00Z"}
  ]
}
```

## Network Debug

### Network Diagnostics

```http
GET /vms/{id}/network-debug
```

**Response:**
```json
{
  "vm_name": "ubuntu-dev",
  "interfaces": [
    {
      "name": "eth0",
      "mac": "52:54:00:12:34:56",
      "ip_addresses": ["10.244.0.5"],
      "state": "up"
    }
  ],
  "dns": {
    "nameservers": ["10.96.0.10"],
    "search_domains": ["default.svc.cluster.local"]
  },
  "issues": []
}
```

## Storage Intelligence

### Storage Analysis

```http
GET /vms/{id}/storage-intelligence
```

**Response:**
```json
{
  "vm_name": "ubuntu-dev",
  "volumes": [
    {
      "name": "rootdisk",
      "pvc_name": "ubuntu-dev-rootdisk",
      "storage_class": "local-path",
      "capacity": "20Gi",
      "used": "5Gi",
      "health": "healthy"
    }
  ],
  "snapshots": [
    {
      "name": "snapshot-1",
      "created_at": "2024-01-14T00:00:00Z",
      "size": "5Gi"
    }
  ],
  "snapshot_lineage": ["snapshot-1 → current"]
}
```

## Capacity Planning

### Capacity Forecast

```http
GET /metrics/capacity
```

**Response:**
```json
{
  "cpu": {
    "current_usage_percent": 65.2,
    "trend": "increasing",
    "exhaustion_estimate": "2024-02-15T00:00:00Z",
    "days_remaining": 31
  },
  "memory": {
    "current_usage_percent": 78.5,
    "trend": "stable",
    "exhaustion_estimate": null,
    "days_remaining": null
  },
  "recommendations": [
    "Consider adding nodes before CPU exhaustion in ~31 days"
  ]
}
```

## Incidents

### Active Incidents

```http
GET /incidents
```

**Response:**
```json
{
  "incidents": [
    {
      "id": "inc-001",
      "type": "node_failure",
      "severity": "critical",
      "affected_vms": ["vm-1", "vm-2", "vm-3"],
      "node": "worker-3",
      "detected_at": "2024-01-15T11:00:00Z",
      "message": "Node worker-3 is NotReady, 3 VMs affected"
    }
  ],
  "total": 1
}
```

## Network policies and Cilium

All routes accept optional `?namespace=<ns>` (validated); when omitted, the server default namespace is used.

### List NetworkPolicies

```http
GET /network-policies?namespace=default
```

### Get NetworkPolicy

```http
GET /network-policies/{name}?namespace=default
```

### Create / replace / patch / delete NetworkPolicy (write access)

```http
POST /network-policies?namespace=default
Content-Type: application/json
```

Body: full `NetworkPolicy` object (including `metadata.name`).

```http
PUT /network-policies/{name}?namespace=default
PATCH /network-policies/{name}?namespace=default
DELETE /network-policies/{name}?namespace=default
```

Merge patch body for `PATCH`: JSON Merge Patch fragment applied to the existing object.

### Dry-run create

```http
POST /network-policies/dry-run?namespace=default
Content-Type: application/json

{ "policy": { "metadata": { "name": "allow-dns" }, "spec": { ... } } }
```

### Simulate (dry-run + shallow spec diff)

```http
POST /network-policies/simulate?namespace=default
Content-Type: application/json

{
  "proposed": { "metadata": { "name": "allow-dns" }, "spec": { ... } },
  "compare_name": "existing-policy-name"
}
```

Response includes `dry_run` (serialized object) and optional `spec_diff` (shallow key-level comparison of `.spec` maps).

### CiliumNetworkPolicy (dynamic client; CRD must exist)

```http
GET /cilium-network-policies?namespace=default
GET /cilium-network-policies/{name}?namespace=default
POST /cilium-network-policies?namespace=default
PUT /cilium-network-policies/{name}?namespace=default
DELETE /cilium-network-policies/{name}?namespace=default
```

Bodies for write operations are JSON objects compatible with `CiliumNetworkPolicy` (passed as dynamic objects).

## Network observability (Prometheus)

### Aggregates (instant vectors)

```http
GET /network-observability/aggregates?namespace=default
```

Runs a fixed set of PromQL instant queries (pod RX/TX rates, optional `cilium_forward_count_total`, `hubble_flows_processed_total`). Empty `samples` arrays mean the metric is not scraped or has no series. Omit `namespace` for cluster-wide top-k.

## IP address visibility (IPAM-style reads)

### VMI interface IPs (KubeVirt)

```http
GET /ipam/vmi-ips?namespace=default
```

### Service ClusterIPs

```http
GET /ipam/service-ips?namespace=default
```

### MetalLB IPAddressPool (best-effort)

```http
GET /ipam/metallb-pools?namespace=metallb-system
```

Returns an empty list if the CRD is not installed. Defaults to namespace `metallb-system` when `namespace` is omitted.

## Bulk Operations

### Batch VM Action

```http
POST /vms/bulk
Content-Type: application/json

{
  "action": "restart",
  "vm_names": ["vm-1", "vm-2", "vm-3"]
}
```

Supported actions: `start`, `stop`, `restart`, `delete`, `migrate`

**Response:**
```json
{
  "action": "restart",
  "total": 3,
  "succeeded": 3,
  "failed": 0,
  "results": [
    {"vm_name": "vm-1", "status": "success"},
    {"vm_name": "vm-2", "status": "success"},
    {"vm_name": "vm-3", "status": "success"}
  ]
}
```

## Plugins

### List Plugins

```http
GET /plugins
```

**Response:**
```json
{
  "plugins": [
    {
      "id": "backup-provider",
      "name": "Backup Provider",
      "version": "1.0.0",
      "enabled": true,
      "description": "Automated VM backup plugin"
    }
  ]
}
```

### Get Plugin

```http
GET /plugins/{id}
```

### Register Plugin

```http
POST /plugins
Content-Type: application/json

{
  "id": "custom-metrics",
  "name": "Custom Metrics Provider",
  "version": "1.0.0",
  "description": "Custom metrics collection plugin",
  "enabled": true
}
```

### Unregister Plugin (Admin only)

```http
DELETE /plugins/{id}
```

Requires Admin role. Returns 403 for Developer/Viewer roles.

### Toggle Plugin

```http
POST /plugins/{id}/toggle
```

Enables or disables a registered plugin.

## VM Events

### Get VM Events

```http
GET /vms/{id}/events
```

Returns Kubernetes events related to the VM, sorted by most recent first.

**Response:**
```json
[
  {
    "name": "ubuntu-dev.1234abcd",
    "kind": "Normal",
    "reason": "Started",
    "message": "VirtualMachineInstance started",
    "event_type": "Normal",
    "source_component": "virt-handler",
    "involved_object_name": "ubuntu-dev",
    "involved_object_kind": "VirtualMachineInstance",
    "count": 1,
    "first_timestamp": "2024-01-15T10:30:00Z",
    "last_timestamp": "2024-01-15T10:30:00Z"
  }
]
```

## Audit Log

### Get Audit Log

```http
GET /audit?limit=100&offset=0
```

Returns audit entries for all mutation operations (POST, PUT, DELETE), most recent first.

**Response:**
```json
{
  "entries": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "timestamp": "2024-01-15T12:00:00Z",
      "username": "admin",
      "role": "Admin",
      "action": "create_vm",
      "resource_type": "vm",
      "resource_id": "my-vm",
      "method": "POST",
      "path": "/api/v1/vms",
      "status_code": 201,
      "request_id": "abc-123"
    }
  ],
  "total": 42
}
```

## Prometheus App Metrics

### Metrics Endpoint

```http
GET /metrics
```

Returns application-level metrics in Prometheus text exposition format. This endpoint is **unauthenticated** for Prometheus scraping.

**Exported metrics:**
- `ragnarok_http_requests_total{method, path, status}` - Total request count
- `ragnarok_http_request_duration_seconds{method, path}` - Request latency histogram
- `ragnarok_http_errors_total{method, path, status}` - Error response count (4xx/5xx)

## Health

### Health Check

```http
GET /health
```

**Response:**
```json
{
  "status": "healthy",
  "version": "0.3.0"
}
```

### Readiness Check

```http
GET /ready
```

## Error Responses

All errors follow this format:

```json
{
  "error": "Error message here",
  "code": "ERROR_CODE",
  "details": {}
}
```

**Status Codes:**
- `200` - Success
- `201` - Created
- `202` - Accepted (async operations like start/stop)
- `204` - No Content (delete operations)
- `400` - Bad Request / Validation Error
- `401` - Unauthorized (missing or invalid token)
- `403` - Forbidden (insufficient role or namespace access denied)
- `404` - Not Found
- `409` - Conflict (VM was modified concurrently — retry)
- `429` - Too Many Requests (rate limited — login endpoint)
- `500` - Internal Server Error
- `502` - Bad Gateway (Kubernetes API unreachable)

## Request Headers

All responses include an `X-Request-Id` header. Clients may send their own `X-Request-Id` (max 128 chars) which will be echoed back; otherwise a UUID is generated.

## Rate Limiting

- **Global**: 120 requests per 60 seconds per IP across all API endpoints (configurable via `RAGNAROK_RATE_LIMIT_PER_MINUTE`)
- **Login endpoint**: Additional 10 attempts per 60 seconds per IP
- **AI batch endpoints**: Maximum 50 VMs per batch request
- **NLP prompt**: Maximum 2000 characters

When rate limited, the server returns HTTP 429 with:
```json
{"error": "Rate limit exceeded. Please slow down.", "code": "RATE_LIMITED", "status": 429}
```

## Authorization Levels

| Role | Read | Write (create/start/stop) | Destructive (delete) |
|------|------|---------------------------|----------------------|
| Admin | Yes | Yes | Yes |
| Developer | Yes | Yes | No (403) |
| Viewer | Yes | No (403) | No (403) |

Destructive operations requiring Admin role: `DELETE /vms/{id}`, `DELETE /plugins/{id}`, bulk delete action.

## Pagination

All list endpoints (`/vms`, `/networks`, `/storage/volumes`, `/plugins`) support pagination:

```
GET /vms?page=1&per_page=50
```

| Parameter | Default | Range | Description |
|-----------|---------|-------|-------------|
| `page` | 1 | 1+ | Page number |
| `per_page` | 50 | 1-200 | Items per page |

Response includes pagination metadata:
```json
{
  "items": [...],
  "total": 150,
  "page": 1,
  "per_page": 50,
  "total_pages": 3
}
```
