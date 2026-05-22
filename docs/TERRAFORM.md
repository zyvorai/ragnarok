# Terraform Provider

Provider source: `terraform/provider/ragnarok/`

## Local install

```bash
make -C terraform/provider/ragnarok install
```

## Example

```hcl
terraform {
  required_providers {
    ragnarok = {
      source  = "ssahani/ragnarok"
      version = "0.4.0"
    }
  }
}

provider "ragnarok" {
  api_url    = "https://ragnarok.example.com/api/v1"
  token      = var.ragnarok_token
  cluster_id = "prod"
}

resource "ragnarok_vm" "web" {
  name   = "web-01"
  cpu    = 2
  memory = "4Gi"
  disk   = "20Gi"
  image  = "quay.io/containerdisks/ubuntu:22.04"
}

resource "ragnarok_template" "small_ubuntu" {
  name        = "Small Ubuntu"
  description = "Dev default"
  cpu         = 2
  memory      = "4Gi"
  disk        = "20Gi"
  image       = "quay.io/containerdisks/ubuntu:22.04"
}
```

## Registry publish

See [terraform/provider/ragnarok/REGISTRY.md](../terraform/provider/ragnarok/REGISTRY.md). CI builds provider binaries on `v*` tags.
