#!/usr/bin/env bash
# Install RuntimePool CRD and default pool manifests.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
kubectl apply -f "${ROOT}/operator/config/runtime-pool-crd.yaml"
kubectl apply -f "${ROOT}/deploy/confidential/runtime-pools/"
echo "RuntimePool CRD and default pools applied."
