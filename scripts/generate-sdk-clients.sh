#!/usr/bin/env bash
# Regenerate SDK clients from docs/openapi.yaml (Track 5 S2).
# Requires: npx (@openapitools/openapi-generator-cli) OR manual sync of sdk/*.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SPEC="${ROOT}/docs/openapi.yaml"

echo "OpenAPI spec: ${SPEC}"
echo ""
echo "Optional full codegen (install once):"
echo "  npx @openapitools/openapi-generator-cli generate \\"
echo "    -i ${SPEC} \\"
echo "    -g typescript-fetch \\"
echo "    -o ${ROOT}/sdk/typescript/generated"
echo ""
echo "Hand-maintained clients: sdk/typescript/ragnarok.ts, sdk/python/ragnarok_client.py"
echo "Keep them aligned with paths in openapi.yaml when adding endpoints."
