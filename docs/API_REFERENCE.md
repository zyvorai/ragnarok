# API Reference

The canonical REST API documentation is **[API.md](API.md)**.

## Base URL

```
https://<host>/api/v1
```

## Authentication

```http
Authorization: Bearer <jwt>
X-Cluster-Id: <optional-cluster-id>
X-Request-Id: <echoed on response>
```

Obtain a token via `POST /api/v1/auth/login`.

## Common patterns

- List endpoints support `?page=1&per_page=50` (max 200).
- VM IDs use `namespace/name` or `name` (default namespace).
- Admin-only: user management, cluster registration, destructive deletes (see route groups in `backend/src/main.rs`).

## OpenAPI

Use the in-app **API Playground** (`/playground`) for quick requests against a running instance.

For endpoint details, see sections in [API.md](API.md): VMs, storage, networks, AI, GitOps, backups, audit, clusters.
