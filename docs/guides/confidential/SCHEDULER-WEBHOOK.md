# Confidential scheduler admission webhook

Ragnarok exposes `POST /api/v1/confidential/scheduler/admit` for placement validation against runtime pools and TEE node labels.

## Install (lab / production)

1. Ensure the backend Service is reachable from the API server (`ragnarok-backend` in namespace `ragnarok`).
2. Issue TLS for the webhook (cert-manager recommended):

```bash
kubectl apply -f deploy/confidential/scheduler-admission-webhook-certs.yaml
kubectl apply -f deploy/confidential/scheduler-admission-webhook.yaml
```

3. Patch `caBundle` in the ValidatingWebhookConfiguration if not using cert-manager injection.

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
