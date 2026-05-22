# VM Templates

Templates store reusable VM specifications (CPU, memory, disk, image).

## UI

Platform → Templates: create, edit, delete (admin). Create VM wizard can pick a template.

## API

- `GET /api/v1/templates`
- `POST /api/v1/templates` (admin)
- `DELETE /api/v1/templates/{id}` (admin)

## Save VM as template

From VM detail or API: save current spec as a new template.

## Terraform

```hcl
resource "ragnarok_template" "dev" {
  name  = "Dev Ubuntu"
  cpu   = 2
  memory = "4Gi"
  disk  = "20Gi"
  image = "quay.io/containerdisks/ubuntu:22.04"
}
```
