#!/usr/bin/env bash
# Install confidential scheduler validating webhook (cert-manager + TLS listener on backend).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
NAMESPACE="${RAGNAROK_NAMESPACE:-ragnarok}"
ENFORCE_NS="${ENFORCE_NAMESPACE:-ragnarok-vms}"

usage() {
  sed -n '2,20p' "$0"
}

for arg in "$@"; do
  case "$arg" in
    -h|--help) usage; exit 0 ;;
    *) echo "Unknown option: $arg" >&2; exit 1 ;;
  esac
done

echo "==> Scheduler admission webhook (namespace: ${NAMESPACE})"

if kubectl get crd certificates.cert-manager.io &>/dev/null; then
  kubectl apply -f "${REPO_ROOT}/deploy/confidential/scheduler-admission-webhook-certs.yaml"
  echo "    Waiting for Certificate ragnarok-scheduler-webhook..."
  kubectl wait --for=condition=Ready certificate/ragnarok-scheduler-webhook -n "${NAMESPACE}" --timeout=120s 2>/dev/null || true
else
  echo "WARN: cert-manager not found — generating self-signed TLS secret"
  tmp="$(mktemp -d)"
  openssl req -x509 -nodes -days 365 -newkey rsa:2048 \
    -keyout "${tmp}/tls.key" -out "${tmp}/tls.crt" \
    -subj "/CN=ragnarok-scheduler-webhook.${NAMESPACE}.svc" \
    -addext "subjectAltName=DNS:ragnarok-backend.${NAMESPACE}.svc,DNS:ragnarok-backend.${NAMESPACE}.svc.cluster.local,DNS:ragnarok-scheduler-webhook.${NAMESPACE}.svc,DNS:ragnarok-scheduler-webhook.${NAMESPACE}.svc.cluster.local" 2>/dev/null \
    || openssl req -x509 -nodes -days 365 -newkey rsa:2048 \
      -keyout "${tmp}/tls.key" -out "${tmp}/tls.crt" \
      -subj "/CN=ragnarok-scheduler-webhook.${NAMESPACE}.svc"
  kubectl create secret tls ragnarok-scheduler-webhook-tls \
    --cert="${tmp}/tls.crt" --key="${tmp}/tls.key" \
    -n "${NAMESPACE}" --dry-run=client -o yaml | kubectl apply -f -
  rm -rf "${tmp}"
fi

kubectl patch deployment/ragnarok-backend -n "${NAMESPACE}" \
  --type=strategic \
  --patch-file "${REPO_ROOT}/deploy/confidential/backend-webhook-tls-patch.yaml"
kubectl apply -f "${REPO_ROOT}/deploy/confidential/scheduler-admission-webhook.yaml"

echo "==> Restart backend to pick up webhook TLS mount"
kubectl rollout restart deployment/ragnarok-backend -n "${NAMESPACE}"
kubectl rollout status deployment/ragnarok-backend -n "${NAMESPACE}" --timeout=180s

echo "==> Label namespace for fail-closed enforcement: ${ENFORCE_NS}"
kubectl label namespace "${ENFORCE_NS}" ragnarok.zyvor.dev/confidential-enforcement=true --overwrite

echo "OK: webhook installed. Pods in labeled namespaces with pool labels are validated on CREATE."
echo "    Docs: docs/guides/confidential/SCHEDULER-WEBHOOK.md"
