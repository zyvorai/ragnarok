# User Guide

## Dashboard

Cluster overview: VM counts, capacity hints, and quick links.

## Virtual machines

- **List** (`/vms`): search, bulk start/stop/restart/delete, multi-select bar.
- **Detail** (`/vms/:id`): tabs — Overview, Console, Metrics, Network, Storage, Events, Diagnosis, Topology, Changes, Developer.
- **Create** (`/vms/create`): wizard or templates.

## Platform (`/platform`)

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

## Settings

Profile, Grafana link, LDAP (admin), notifications.

## CLI

See [DEVELOPMENT.md](DEVELOPMENT.md#cli) — `rgn` subcommands: `vms`, `clusters`, `templates`, `gitops`, `quotas`, `users`, `snapshots`, `nlp`, `audit`.
