# User Guide

The console is light-first and editorial: sticky top nav, product localnav, a centered hero, then section bands. Tables and forms sit in a workbench. English only. Appearance is light or dark.

## Dashboard (`/`)

Cluster overview: family paths (Confidential / Ephemera / Intelligence), fleet stats, and a VM workbench.

## Virtual machines

- **List** (`/vms`): search, bulk start/stop/restart/delete, multi-select bar.
- **Detail** (`/vms/:id`): tabs — Overview, Console, Metrics, Network, Storage, Events, Diagnosis, Topology, Changes, Developer.
- **Create** (`/vms/create`): wizard or templates (Create VM in the top nav).

## Confidential (`/confidential`)

Attestation, fleet trust, and sovereign status. Compare TEE paths in the chapter band, then operate in the workbench.

## Intelligence (`/intelligence`)

Explainable signals and Zyra. Open Zyra from the sparkle control in the top nav (overlay drawer), not a persistent sidebar.

## Platform (`/platform`)

Sibling pages (templates, clusters, backups, …) are localnav links under Platform.

| Section | Purpose |
|---------|---------|
| Templates | Reusable VM specs |
| Clusters | Multi-cluster registry |
| Network policies | Read-only policy summary |
| Service mesh | Prometheus network aggregates |
| Backups | S3 policies + Velero backups |
| Snapshot schedules | Cron + retention |
| Quotas | Per-namespace or per-user limits |
| GitOps | Flux/Argo repos, drift, reconcile |
| Grafana | Embedded dashboard when URL configured |

## Security & incidents

- `/security` — heuristic compliance scores
- `/incidents` — war room correlation

## Settings (`/settings`)

Profile, MFA, sessions, Grafana, LDAP/OIDC (admin), notifications. No language picker.

## CLI

See [DEVELOPMENT.md](DEVELOPMENT.md#cli) — `rgn` subcommands: `vms`, `clusters`, `templates`, `gitops`, `quotas`, `users`, `snapshots`, `nlp`, `audit`.
