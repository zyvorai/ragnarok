#!/usr/bin/env bash
# Install External Secrets Operator and a sample ClusterSecretStore for Ragnarok prod.
# Usage: ./scripts/install-external-secrets.sh [namespace]
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
NS="${1:-external-secrets}"

echo "Installing External Secrets Operator into namespace ${NS}..."
helm repo add external-secrets https://charts.external-secrets.io 2>/dev/null || true
helm repo update external-secrets

helm upgrade --install external-secrets external-secrets/external-secrets \
  --namespace "${NS}" \
  --create-namespace \
  --set installCRDs=true \
  --wait

echo ""
echo "Operator installed. Next steps:"
echo "  1. Edit k8s/overlays/prod/externalsecret-ragnarok.yaml with your secret backend refs"
echo "  2. Create ClusterSecretStore (see docs/EXTERNAL_SECRETS_SETUP.md)"
echo "  3. kubectl apply -k ${ROOT}/k8s/overlays/prod"
echo ""
echo "Verify: kubectl get externalsecret -n ragnarok"
