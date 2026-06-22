# Ragnarok Quickstart

## Prerequisites

- Kubernetes 1.28+ with [KubeVirt](https://kubevirt.io) installed
- `helm` 3.8+
- `kubectl` configured against your cluster

## 1. Install

```bash
helm install ragnarok oci://ghcr.io/hypersdk/charts/ragnarok \
  --version 0.4.0 \
  --namespace ragnarok-system \
  --create-namespace \
  --set security.jwtSecret="$(openssl rand -base64 32)"
```

## 2. Verify

```bash
kubectl -n ragnarok-system get pods
kubectl -n ragnarok-system rollout status deployment/ragnarok-backend
```

## 3. Access

```bash
NODE_IP=$(kubectl get nodes -o jsonpath='{.items[0].status.addresses[0].address}')
echo "Dashboard: http://${NODE_IP}:30080"
echo "API:       http://${NODE_IP}:30080/api"
echo "Swagger:   http://${NODE_IP}:30080/api/docs"
```

## 4. First AI Query

```bash
# Via API
curl http://${NODE_IP}:30080/api/ai/analyze \
  -H "Authorization: Bearer <token>" \
  -d '{"query": "What VMs are unhealthy?"}'
```

## 5. After the 30-day trial

Contact [sales@zyvor.dev](mailto:sales@zyvor.dev) — include your cluster size and use case for a tailored quote.
