# Versioning

Ragnarok uses [Semantic Versioning](https://semver.org/) for releases.

| Artifact | Location | Current |
|----------|----------|---------|
| Backend crate | `backend/Cargo.toml` | 0.4.0 |
| CLI `rgn` | same crate | 0.4.0 |
| Helm chart | `charts/ragnarok/Chart.yaml` | 0.4.0 |
| Container images | GHCR tags | `0.4.0` (on `v*` tag) |
| Terraform provider | `terraform/provider/ragnarok` | 0.4.0 |

## Feature milestones vs package version

README sections labeled **v0.3** / **v0.4** describe feature milestones on `main`. The **packaged version** in Cargo/Helm may lag until a GitHub Release is cut.

## Release process

1. Update version in `backend/Cargo.toml`, `charts/ragnarok/Chart.yaml`, `values.yaml`, and `k8s/overlays/prod/kustomization.yaml`.
2. Tag: `git tag v0.4.0 && git push origin v0.4.0`
3. Workflows publish GHCR images (`.github/workflows/release.yml`) and Terraform provider binaries (`.github/workflows/terraform-provider.yml`).
