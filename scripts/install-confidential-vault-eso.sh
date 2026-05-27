#!/usr/bin/env bash
# Optional: apply Vault/ESO example manifests (cluster must already have ESO + Vault).
set -euo pipefail
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
DIR="${REPO_ROOT}/deploy/confidential/vault-eso"

if ! kubectl get crd externalsecrets.external-secrets.io &>/dev/null; then
  echo "WARN: External Secrets Operator CRD not found — install ESO first" >&2
  exit 1
fi

kubectl apply -f "${DIR}/clustersecretstore-example.yaml"
kubectl apply -f "${DIR}/externalsecret-example.yaml"
echo "OK: example Vault/ESO manifests applied. See docs/guides/confidential/VAULT-ESO-SECRET-RELEASE.md"
