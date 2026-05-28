#!/usr/bin/env bash
# Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
# Build Terraform provider binaries and print registry publish steps.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROVIDER_DIR="$ROOT/terraform/provider/ragnarok"
VERSION="${1:-0.4.0}"

echo "==> Building Terraform provider ragnarok v${VERSION}"
make -C "$PROVIDER_DIR" install VERSION="$VERSION"

echo ""
echo "==> Local install complete (~/.terraform.d/plugins/registry.terraform.io/ssahani/ragnarok/${VERSION}/)"
echo ""
echo "To publish to the Terraform Registry:"
echo "  1. Tag release: git tag v${VERSION} && git push origin v${VERSION}"
echo "  2. CI (.github/workflows/terraform-provider.yml) builds multi-platform artifacts"
echo "  3. Connect repo at https://registry.terraform.io/publish-provider"
echo "  4. Sign release artifacts per HashiCorp GPG requirements (see terraform/provider/ragnarok/REGISTRY.md)"
echo ""
echo "Provider metadata: $PROVIDER_DIR/.registry/provider.json"
