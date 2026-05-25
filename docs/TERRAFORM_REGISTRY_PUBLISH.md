# Terraform Registry publish (Track 5 S2)

## Prerequisites

- GitHub repo connected at [registry.terraform.io/publish-provider](https://registry.terraform.io/publish-provider)
- GPG key for release signing (HashiCorp requirement)
- Tag `v*` triggers `.github/workflows/terraform-provider.yml` (multi-platform binaries)

## Steps

1. Bump version in `terraform/provider/ragnarok/.registry/provider.json` and `Makefile`.
2. Tag and push:
   ```bash
   git tag v0.4.1
   git push origin v0.4.1
   ```
3. Wait for CI artifacts on the release.
4. Complete provider portal signing flow with GPG detached signatures.
5. Users install:
   ```hcl
   terraform {
     required_providers {
       ragnarok = {
         source  = "ssahani/ragnarok"
         version = "~> 0.4"
       }
     }
   }
   ```

Local dev install: `make -C terraform/provider/ragnarok install`

See [terraform/provider/ragnarok/REGISTRY.md](../terraform/provider/ragnarok/REGISTRY.md).
