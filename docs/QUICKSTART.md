# Quick Start

Get Ragnarok running in about 10 minutes.

## Prerequisites

- Kubernetes 1.28+ with **KubeVirt** installed
- `kubectl` and `helm` 3.x
- (Optional) Prometheus for metrics tabs

## Install with Helm

```bash
git clone https://github.com/zyvorai/ragnarok.git
cd ragnarok

helm dependency update ./charts/ragnarok

helm install ragnarok ./charts/ragnarok \
  --namespace ragnarok \
  --create-namespace \
  --set security.jwtSecret="$(openssl rand -base64 32)" \
  --set postgresql.auth.password="$(openssl rand -base64 16)" \
  --set backend.database.url="postgres://ragnarok:$(openssl rand -base64 16)@ragnarok-postgresql:5432/ragnarok"
```

For SQLite-only dev:

```bash
--set postgresql.enabled=false \
--set backend.database.url="sqlite:///data/ragnarok.db"
```

## Access the UI

```bash
kubectl port-forward -n ragnarok svc/ragnarok-frontend 3000:80
```

Open http://localhost:3000. Sign in from the Store hero (Designed to operate. → **Sign in**), using the default admin from your deployment values.

## Create a VM

Use the UI wizard, natural language on the AI dashboard, or the CLI:

```bash
export RAGNAROK_TOKEN="<jwt-from-login>"
rgn vms create web-01 --cpu 2 --memory 4Gi
```

## Next steps

- [Helm guide](HELM.md)
- [Configuration](CONFIGURATION.md)
- [API reference](API_REFERENCE.md)
- [Development](DEVELOPMENT.md)
