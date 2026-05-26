# Cilium and NetworkPolicy validation checklist (Track 2 P2)

Use after deploying `k8s/overlays/prod` or a Cilium-enabled cluster.

## Prerequisites

- [ ] Cilium agent pods healthy: `kubectl -n kube-system get pods -l k8s-app=cilium`
- [ ] Hubble relay/UI optional but recommended for flow visibility
- [ ] Ragnarok namespace exists: `kubectl get ns ragnarok`

## NetworkPolicy smoke tests

- [ ] Backend accepts traffic from Ingress / NodePort on API port
- [ ] Frontend can reach backend Service (`/api/v1/health` or `/ready` via proxy)
- [ ] Backend can reach Kubernetes API (list namespaces, VMs)
- [ ] Backend can reach PostgreSQL Service on port 5432
- [ ] Deny-by-default: unrelated namespace cannot reach `ragnarok-backend` without policy

## Cilium-specific

- [ ] `cilium connectivity test` passes (or `cilium status` shows no errors)
- [ ] DNS policies allow CoreDNS if using FQDN policies
- [ ] L7 HTTP policies (if enabled) allow Grafana/Prometheus scrape paths documented in `docs/MONITORING.md`

## Upgrade runbook (summary)

1. Snapshot etcd / backup cluster state.
2. Upgrade Cilium chart one minor version at a time.
3. Run connectivity test before and after.
4. Roll Ragnarok backend pods if policies change: `kubectl rollout restart deployment/ragnarok-backend -n ragnarok`

## Scripts

- `scripts/ragnarok.sh test` — API smoke against deployed endpoint
- `scripts/deploy-all-remote.sh --quick` — rebuild and roll deployments
