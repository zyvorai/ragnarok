
# KubeVM Studio API Documentation

Base URL: `http://localhost:8080/api/v1`

## Authentication

Currently using JWT tokens. Include in requests:

```
Authorization: Bearer <token>
```

## Virtual Machines

### List VMs

```http
GET /vms
```

**Response:**
```json
{
  "vms": [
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
  "total": 1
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
  "auto_start": true
}
```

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

### Delete VM

```http
DELETE /vms/{id}
```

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

## Health

### Health Check

```http
GET /health
```

**Response:**
```json
{
  "status": "healthy",
  "version": "0.1.0"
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
- `400` - Bad Request
- `401` - Unauthorized
- `403` - Forbidden
- `404` - Not Found
- `500` - Internal Server Error
- `501` - Not Implemented

## Rate Limiting

- 1000 requests per hour per user
- WebSocket connections limited to 10 concurrent per user

## Pagination

For list endpoints, use:

```
GET /vms?page=1&limit=20
```

## Filtering

```
GET /vms?status=running&namespace=default
```

## Sorting

```
GET /vms?sort=created_at&order=desc
```
