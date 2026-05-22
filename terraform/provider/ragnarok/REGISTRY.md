# Publishing to the Terraform Registry

This provider uses the [Terraform Registry protocol](https://developer.hashicorp.com/terraform/registry/providers/publishing).

## Layout

- `.registry/provider.json` — provider metadata for registry validation
- `Makefile` — local `make install` to `~/.terraform.d/plugins/registry.terraform.io/ssahani/ragnarok/0.4.0/...`

## Local install

```bash
make -C terraform/provider/ragnarok install
```

In Terraform:

```hcl
terraform {
  required_providers {
    ragnarok = {
      source  = "ssahani/ragnarok"
      version = "0.4.0"
    }
  }
}
```

## CI release

Tag `v*` triggers `.github/workflows/terraform-provider.yml`, which builds multi-platform binaries.

To publish to the public registry, connect the GitHub repo in [HashiCorp's provider portal](https://registry.terraform.io/publish-provider) and sign release artifacts per their GPG requirements.
