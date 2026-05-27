# Confidential scheduler admission webhook

Ragnarok exposes `POST /api/v1/confidential/scheduler/admit` for placement validation against runtime pools and TEE node labels.

## Install (lab / production)

Use the install script (cert-manager or self-signed TLS, backend patch for port **8443**, webhook Service):

```bash
./scripts/install-confidential-scheduler-webhook.sh
```

Or as part of fabric install:

```bash
./scripts/install-confidential-fabric.sh --webhook
```

The backend mounts TLS at `/etc/webhook-tls` and listens on `RAGNAROK_WEBHOOK_TLS_PORT` (default 8443). The Service maps port 443 → targetPort 8443.

Manual steps:

```bash
kubectl apply -f deploy/confidential/scheduler-admission-webhook-certs.yaml
kubectl apply -f deploy/confidential/backend-webhook-tls-patch.yaml
kubectl apply -f deploy/confidential/scheduler-admission-webhook.yaml
kubectl rollout restart deployment/ragnarok-backend -n ragnarok
```

Smoke test: `./scripts/test-confidential-webhook-e2e.sh`

## Fail-closed policy

The webhook manifest uses:

- `failurePolicy: Fail` — API server rejects pod creation when the webhook is unreachable or returns an error.
- `namespaceSelector` — only namespaces labeled `ragnarok.zyvor.dev/confidential-enforcement=true`.

Label a namespace to enforce admission:

```bash
kubectl label namespace my-tenant ragnarok.zyvor.dev/confidential-enforcement=true
```

Namespaces without the label are not validated by this webhook (advisory API remains available).

## Advisory-only mode

For clusters without the webhook, call the admit API from CI or a custom scheduler extender. Document in runbooks that enforcement is **not** automatic until the webhook is installed and namespaces are labeled.
