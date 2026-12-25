# Ragnarok — Feature Guide

> **The AI-powered VM management platform for Kubernetes.**

Ragnarok is a unified control plane for KubeVirt virtual machines on Kubernetes, pairing a beautiful React dashboard with a fast Rust API, a KubeVirt operator, and an embedded AI operations layer. Provision VMs from templates or plain English, watch an AI copilot correlate incidents and propose fixes, track costs, and run hardware-attested confidential workloads — all from one interface. It ships with a CLI, SDKs, Terraform/Ansible tooling, and Helm-based install, and degrades gracefully offline where AI providers are absent.

**40+** REST API route groups · **7** specialist AI agents · **3** LLM providers supported · **26** dashboard views · **3** language SDKs

This is the customer-facing onboarding guide — how to access the product, your first workflows, and how to use every feature. A print-ready PDF of the same content sits alongside this file.

## Contents

0. [Getting started — access & first workflows](#getting-started)
1. [Virtual Machine Lifecycle](#1-virtual-machine-lifecycle)
2. [Zyra AI Assistant](#2-zyra-ai-assistant)
3. [Operational Intelligence & Healing](#3-operational-intelligence-healing)
4. [Cost & FinOps](#4-cost-finops)
5. [Storage & Networking](#5-storage-networking)
6. [Backup, Snapshots & Disaster Recovery](#6-backup,-snapshots-disaster-recovery)
7. [Confidential Computing](#7-confidential-computing)
8. [Security, Identity & Governance](#8-security,-identity-governance)
9. [Multi-Cluster & GitOps](#9-multi-cluster-gitops)
10. [Observability & Monitoring](#10-observability-monitoring)
11. [Automation & Integrations](#11-automation-integrations)
12. [Deployment & Operations](#12-deployment-operations)
13. [Platform Ecosystem](#13-platform-ecosystem)

## Getting started

**How to access it**

- **Web:** React editorial console served by the frontend service. Reach it by port-forwarding: `kubectl port-forward -n ragnarok svc/ragnarok-frontend 3000:80`, then open http://localhost:3000. Key routes: `/vms` (list), `/vms/create` (wizard), `/platform` (templates, clusters, backups, quotas, GitOps), `/security`, `/incidents`, `/playground`, and Zyra (overlay drawer) plus Intelligence for natural-language ops.
- **CLI:** `rgn` Rust CLI (export `RAGNAROK_TOKEN=` first), e.g. `rgn vms create web-01 --cpu 2 --memory 4Gi`; subcommands: `vms`, `clusters`, `templates`, `gitops`, `quotas`, `users`, `snapshots`, `nlp`, `confidential`, `audit`. Cluster-native alternative: manage KubeVirt CRDs directly with `kubectl` (`VirtualMachine`, `VirtualMachineSnapshot`, `DataVolume`, plus Ragnarok's `RagnarokInstance`/`RuntimePool` operator CRs). Natural-language interface: `rgn nlp "Create a 2 core 8Gi VM named app-1"` or `POST /api/v1/ai/nlp/parse` (see docs/AI_NL.md).
- **API:** REST API under base `https:///api/v1` (dev: `http://localhost:5010/api/v1`). Authenticate with `Authorization: Bearer `; optional `X-Cluster-Id` targets a registered cluster and every response echoes `X-Request-Id`. List endpoints paginate with `?page=1&per_page=50` (max 200). Full reference: docs/API_REFERENCE.md and docs/API.md; live probing via the in-app Playground at `/playground`.
- **Login:** JWT login: `POST /api/v1/auth/login` with `{"username","password"}` returns a `token` (bearer) + `refresh_token` (`POST /api/v1/auth/refresh`). Admin credentials come from the deployment secret (`RAGNAROK_ADMIN_PASSWORD_HASH`, a bcrypt hash you set at install). Local bcrypt users, LDAP, and OIDC SSO are all supported; TOTP MFA can be required org-wide.
- **Needs:** A Kubernetes 1.28+ cluster with KubeVirt installed (Ragnarok does not install KubeVirt for you); `kubectl` and Helm 3.x on your workstation, Prometheus optional for metrics tabs.

**Your first workflows**

- **Install Ragnarok and sign in**
  1. Ensure a Kubernetes 1.28+ cluster has KubeVirt installed (`kubectl get kubevirt -A`).
  1. Create the JWT + admin secret: `kubectl create secret generic ragnarok-secrets --from-literal=jwt-secret="$(openssl rand -base64 32)" --from-literal=admin-password-hash="$(htpasswd -nbBC 12 '' "${ADMIN_PASSWORD:?set ADMIN_PASSWORD}" | cut -d: -f2)" -n ragnarok`.
  1. `helm dependency update ./charts/ragnarok` then `helm install ragnarok ./charts/ragnarok --namespace ragnarok --create-namespace --set security.jwtSecret="$(openssl rand -base64 32)"`.
  1. `kubectl port-forward -n ragnarok svc/ragnarok-frontend 3000:80` and open http://localhost:3000, then sign in with your admin credentials.
- **Create your first VM**
  1. In the UI go to Virtual Machines -> Create VM and fill the wizard (name `my-first-vm`, CPU 2, Memory 4Gi, Disk 20Gi, Image `ubuntu:22.04`), or start from a template.
  1. Or describe it in English on the AI dashboard / `rgn nlp "Ubuntu 22.04, 4GB RAM, 2 cores, named web-01"` to get a structured spec.
  1. Or run `rgn vms create web-01 --cpu 2 --memory 4Gi`, or `POST /api/v1/vms` with `{"name","cpu","memory","disk","image"}`.
  1. Confirm it is running in the VM list and open the Console tab (VNC or serial) to reach the machine.
- **Operate and observe a VM**
  1. From the VM detail page use Start / Stop / Restart / Clone, or hot-plug disks and NICs under hardware editing.
  1. Watch the Metrics tab (Prometheus) and the Diagnosis tab for root-cause reasoning when a VM is unhealthy (`GET /api/v1/vms/{id}/root-cause`).
  1. Select several VMs in the list and use the multi-select bar for bulk start/stop/restart/migrate (`POST /api/v1/vms/bulk`).
  1. Review the Events, Topology, and Changes tabs to see Kubernetes events, dependency graph, and drift from baseline.
- **Enable Zyra AI and approve a fix**
  1. In Settings -> Admin -> AI Providers add an OpenAI, Anthropic Claude, or local Ollama endpoint and run the health test (`POST /api/v1/zeus/providers/{id}/test`).
  1. Ask a question in the Zyra drawer (`POST /api/v1/zeus/ask`, streaming via `GET /api/v1/zeus/ask/stream`); it auto-routes to a specialist agent.
  1. When Zyra proposes a remediation, open the action queue (`GET /api/v1/zeus/actions`) and approve or reject it (`POST /api/v1/zeus/actions/{id}/approve`).
  1. Heuristics work with no provider configured; the LLM only synthesizes the narrative on top of deterministic facts.
- **Protect VMs with snapshots and backups**
  1. Snapshot a VM on demand from the VM detail page or `POST /api/v1/vms/{id}/snapshot` (backed by KubeVirt `VirtualMachineSnapshot`).
  1. Create a cron snapshot schedule with retention under Platform -> Snapshot schedules (`POST /api/v1/snapshot-schedules`).
  1. Define an S3 Velero backup policy under Platform -> Backups and sync it to a Velero `Schedule` (`POST /api/v1/backups/policies` then `POST /api/v1/backups/policies/sync-velero`).
  1. Check recovery posture and trigger restores via `GET /api/v1/backups/dr/status` and `POST /api/v1/backups/velero/restore`.

## 1. Virtual Machine Lifecycle

_Full KubeVirt VM management — create, run, edit, and console into machines without touching YAML._

| VM Detail Tab | What it shows |
|---|---|
| Overview | State, hardware summary, and confidential trust card |
| Console | In-browser VNC and serial access |
| Metrics | Per-VM CPU and memory charts from Prometheus |
| Network / Storage | Attached NICs, volumes, and health |
| Diagnosis | Root-cause analysis and state reasoning |
| Topology / Changes | Dependency graph and change history |

- **VM Provisioning Wizard** — Create VMs through a guided wizard or reusable templates with validated CPU, memory, disk, and image inputs. — _Ship reliable VMs without hand-editing error-prone KubeVirt manifests._
  - **How:** Web: Virtual Machines -> Create VM (`/vms/create`), wizard or template. REST: `POST /api/v1/vms` with `{name,cpu,memory,disk,image,template_id?}`. CLI: `rgn vms create web-01 --cpu 2 --memory 4Gi`. kubectl: `kubectl apply -f` a KubeVirt `VirtualMachine` manifest.
- **Full Lifecycle Control** — Start, stop, restart, pause, resume, clone, and delete VMs, all namespace-scoped to your access. — _Manage the entire VM lifecycle from one console._
  - **How:** Web: action buttons on the VM detail page. REST: `POST /api/v1/vms/{id}/start`, `/stop`, `/restart`, `POST /api/v1/vms/{id}/clone`, `DELETE /api/v1/vms/{id}` (admin). CLI: `rgn vms start|stop|restart `. kubectl: patch `spec.running` on the `VirtualMachine`.
- **Bulk Operations** — Select up to 100 VMs and start, stop, restart, delete, or migrate them in parallel from a multi-select bar. — _Operate fleets in seconds instead of one VM at a time._
  - **How:** Web: multi-select bar on the `/vms` list. REST: `POST /api/v1/vms/bulk` with `{"action":"restart","vm_names":[...]}` (actions: start, stop, restart, delete, migrate; max 100).
- **Live Hardware Editing** — Adjust CPU cores and memory, add or remove NICs, and hot-plug or hot-unplug disks on running VMs. — _Resize and re-wire workloads without rebuilding them._
  - **How:** Web: VM detail hardware editor (CPU/memory, add/remove NIC, hot-plug/unplug disk). REST: `POST /api/v1/vms/{id}/volumes` and `POST /api/v1/vms/{id}/networks`; CPU/memory via VM update. kubectl: edit the `VirtualMachine` spec.
- **Web Console (VNC & Serial)** — Open VNC graphical and serial text consoles directly in the browser over WebSocket. — _Reach any VM's screen or shell without a jump host._
  - **How:** Web: Console tab on the VM detail page. API: WebSocket `ws:///api/v1/vms/{id}/console?type=serial&token=` (token passed as query param since browsers cannot set upgrade headers). Native equivalent: `virtctl vnc`/`virtctl console`.
- **Templates & Save-as-Template** — Curate reusable VM specs, capture an existing VM's spec as a template, and provision from the catalog. — _Standardize provisioning and cut drift across teams._
  - **How:** Web: Platform -> Templates (curate, save an existing VM as a template, provision from catalog). REST: `GET/POST /api/v1/templates`, `GET /api/v1/templates/{id}`; create a VM with `template_id`. CLI: `rgn templates`.
- **Disk Image Import** — Import VMs from an HTTP/HTTPS disk-image URL via a CDI DataVolume, with example Forklift/MTV manifests for larger migrations. — _Bring existing images into KubeVirt quickly._
  - **How:** Web: Create-VM wizard, import from an HTTP/HTTPS disk-image URL (creates a CDI `DataVolume`). kubectl: `kubectl apply -f` a `DataVolume` CR; example Forklift/MTV manifests are provided for larger migrations.
- **SSH Key Injection** — Manage per-user SSH keys and inject them into VMs through cloud-init. — _Get secure, password-free access to new machines on first boot._
  - **How:** Web: Settings profile -> SSH keys; keys are injected into new VMs via cloud-init at create time. Also settable per-VM through the create wizard / VM spec.

> VMs are addressed as namespace/name and every action respects your Kubernetes RBAC scope.

## 2. Zyra AI Assistant

_A context-aware, multi-agent infrastructure copilot with approval-gated actions._

- **Ask Zyra** — Chat with a persistent, context-aware assistant in a threaded session, with streaming token responses over SSE. — _Get grounded answers about your infrastructure in plain language._
  - **How:** Web: Zyra drawer (top-nav sparkle) or Intelligence → Zyra. REST: `POST /api/v1/zeus/ask` (threaded session), streaming tokens via SSE `GET /api/v1/zeus/ask/stream`; history at `GET /api/v1/zeus/sessions/{id}/messages`.
- **Specialist Agent Routing** — Questions auto-route to one of seven specialists — Architect, DevOps, Kubernetes, Security, SRE, Cost Optimizer, or AI Engineer — with manual override. — _Every question is answered with the right expertise._
  - **How:** Web: agent selector in the Zyra drawer (manual override wins). REST: `GET /api/v1/zeus/agents` lists specialists, `GET /api/v1/zeus/routing` previews the auto-routing rule applied to a prompt.
- **Bring Your Own LLM** — Configure OpenAI, Azure/OpenAI-compatible, Anthropic Claude, or local Ollama providers, with API keys encrypted at rest and health tests. — _Use the model you trust — cloud or fully local._
  - **How:** Web: Settings -> Admin -> AI Providers (add OpenAI/Azure, Anthropic Claude, or local Ollama; keys encrypted at rest). REST: `GET/POST /api/v1/zeus/providers`, `PUT/DELETE /api/v1/zeus/providers/{id}`, health test `POST /api/v1/zeus/providers/{id}/test`, `GET /api/v1/zeus/models`. `OPENAI_API_KEY` auto-seeds a default provider on first boot.
- **Approval-Gated Actions** — Zyra proposes remediations to an action queue that a human must approve before it executes VM start/stop/restart. — _Keep humans in control of every change AI suggests._
  - **How:** Web: action queue in the Zyra drawer. REST: `GET /api/v1/zeus/actions` (pending queue), `POST /api/v1/zeus/actions/{id}/approve` (executes VM start/stop/restart), `POST /api/v1/zeus/actions/{id}/reject`.
- **Natural-Language Provisioning** — Describe a VM in English ("Ubuntu 22.04, 4GB RAM, 2 cores, named web-01") and get a structured spec back. — _Provision at the speed of thought — or fall back to heuristics offline._
  - **How:** Web: AI Dashboard -> Natural Language tab (also wired into the Create-VM wizard). REST: `POST /api/v1/ai/nlp/parse` with `{"prompt":"..."}` (max 2000 chars). CLI: `rgn nlp "Create a 2 core 8Gi VM named app-1"`. Falls back to Rust heuristics offline; set `OPENAI_API_KEY` for LLM-assisted parsing.
- **Proactive Insight Cards** — Zyra drawer plus contextual cards surface insights on the dashboard, VM detail, and incident pages. — _See what needs attention before you go looking._
  - **How:** Web only: the Zyra drawer plus `ZyraProactiveCard` surfaces contextual insights on the Dashboard, VM detail, and Incident pages. No dedicated endpoint — cards are rendered from Zyra session/insight data.

> Deterministic-first: collectors and engines compute the facts; the LLM only synthesizes the narrative and is instructed never to invent metrics.

## 3. Operational Intelligence & Healing

_Collectors gather facts, engines rank hypotheses, and every recommendation is labeled and explainable._

- **Ops Copilot & Root-Cause Analysis** — Correlates events, pods, nodes, and storage into ranked hypotheses with confidence scores and explainable actions. — _Cut incident triage from hours to minutes._
  - **How:** Web: VM Diagnosis tab and the Intelligence hub. REST: `GET /api/v1/vms/{id}/root-cause` (ranked hypotheses + confidence), `GET /api/v1/vms/{id}/state`; legacy `POST /api/v1/intelligence/copilot/ask` remains for compatibility.
- **Incident Correlation Graph** — A war-room view that links related failures across the cluster into a single correlation graph. — _See the blast radius of an incident at a glance._
  - **How:** Web: `/incidents` war-room view. REST: `GET /api/v1/incidents` returns active incidents with affected VMs and correlated node/storage failures.
- **Auto-Healer** — Rule-based remediation for common VM issues — auto-restart with retry limits and scaling hints. — _Recover from routine faults without paging a human._
  - **How:** Rule-based background engine (auto-restart with retry limits, scaling hints); runs server-side and surfaces results in the Intelligence hub. Documented in docs/AI_HEALER.md; healing outcomes appear in the audit log and incident views rather than a direct call endpoint.
- **Capacity Forecasting** — Projects cluster resource exhaustion using exponential-smoothing extrapolation on collected metrics. — _Add capacity before you run out, not after._
  - **How:** Web: Dashboard capacity panel. REST: `GET /api/v1/metrics/capacity` returns per-resource exhaustion estimates and days-remaining from exponential-smoothing extrapolation.
- **Anomaly Detection** — Flags outlier VM behavior against per-VM learned baselines and statistical thresholds. — _Catch drift and misbehavior early._
  - **How:** Web: Intelligence hub and per-VM insight cards flag outliers against learned baselines. Advisory engine output labeled `learned`/`heuristic`; surfaced alongside VM metrics rather than a standalone call.
- **Digital-Twin What-If** — Simulate VM performance and placement scenarios before you commit changes. — _Test decisions safely before they hit production._
  - **How:** Web: Intelligence hub what-if simulator to model VM performance/placement before committing. Advisory; explore via the UI (results labeled by derivation).
- **Migration Risk Assessment** — Scores the risk of a live migration, surfacing blockers including confidential-VM trust gates. — _Move workloads with eyes open._
  - **How:** Web: risk score shown before confirming a live migration. REST: migrations are driven by `POST /api/v1/vms/{id}/migrate` and tracked via `GET /api/v1/migrations`; the risk assessment (including confidential-VM trust gates) is surfaced pre-migration.

> Every signal carries an honesty label — learned, correlated, heuristic, or llm_assisted — so you always know how a conclusion was reached.

## 4. Cost & FinOps

_Track spend and surface rightsizing opportunities across your VM fleet._

- **Cost Summary & Rollups** — Estimate per-VM and cluster cost from CPU/memory allocation and usage patterns. — _See where your infrastructure budget actually goes._
  - **How:** Web: Costs view. REST: `GET /api/v1/cost/cluster-report`, `GET /api/v1/cost/analyze/{vm_name}`, `GET /api/v1/cost/attribution`. Estimates are a heuristic model from CPU/memory allocation and usage.
- **Rightsizing Recommendations** — Surfaces idle and oversized VMs with advisory resize suggestions you choose to apply. — _Reclaim wasted spend on over-provisioned machines._
  - **How:** Web: Costs view surfaces idle/oversized VMs with advisory resize suggestions. REST: recommendations are returned from `GET /api/v1/cost/analyze/{vm_name}`; you choose whether to apply them.
- **Cost Trend & Forecast** — Projects spend trends over time to anticipate budget pressure. — _Plan ahead instead of reacting to the bill._
  - **How:** Web: Costs view trend chart. REST: `GET /api/v1/cost/forecast/{months}` projects spend; trend lines may use simulated growth when billing history is unavailable.

> Cost is a heuristic model based on resource allocation; trend lines may use simulated growth when billing history is unavailable. For production FinOps, pair it with your cloud billing exports.

## 5. Storage & Networking

_Manage the volumes and networks your VMs depend on, with observability built in._

- **Volume Management** — List, create, and attach or detach PVCs to VMs with validated size and storage class. — _Provision storage for VMs without leaving the console._
  - **How:** Web: Storage view. REST: `GET /api/v1/storage/volumes` (paginated), attach via `POST /api/v1/vms/{id}/volumes` with `{volume_name,mount_path}`. kubectl: create a `PersistentVolumeClaim` and reference it in the VM spec.
- **Storage Intelligence** — Track volume health and snapshot lineage, with heuristic StorageClass recommendations. — _Understand and optimize how your VMs consume storage._
  - **How:** Web: VM Storage tab. REST: `GET /api/v1/vms/{id}/storage-intelligence` returns volume health, snapshot lineage, and heuristic StorageClass recommendations.
- **Network Attachments** — List NetworkAttachmentDefinitions and attach or detach secondary networks to VMs. — _Wire multi-network VMs from the UI._
  - **How:** Web: VM Network tab. REST: `GET /api/v1/networks`, attach via `POST /api/v1/vms/{id}/networks` with `{network_name,interface_name}`. kubectl: define a `NetworkAttachmentDefinition` and reference it in the VM spec.
- **Network Policies** — Full CRUD for Kubernetes NetworkPolicies and Cilium policies, with server-side dry-run and simulate. — _Author and validate segmentation before you apply it._
  - **How:** Web: Platform -> Network policies (read-only summary). REST: `GET/POST/PUT/PATCH/DELETE /api/v1/network-policies?namespace=`, plus `POST /api/v1/network-policies/dry-run` and `/simulate`; Cilium via `/api/v1/cilium-network-policies`. kubectl: apply `NetworkPolicy` / `CiliumNetworkPolicy` CRs.
- **IPAM Visibility** — Read-only view of VMI interface IPs, Service ClusterIPs, and best-effort MetalLB pools. — _Answer "what IP is this VM using?" instantly._
  - **How:** REST (read-only): `GET /api/v1/ipam/vmi-ips?namespace=`, `GET /api/v1/ipam/service-ips`, `GET /api/v1/ipam/metallb-pools` (best-effort; empty if the MetalLB CRD is absent). Surfaced in the network views.
- **Network Observability** — Pod traffic aggregates with optional Cilium/Hubble series when those exporters are scraped. — _Spot noisy or unexpected traffic across the fleet._
  - **How:** Web: Platform -> Service mesh / network aggregates. REST: `GET /api/v1/network-observability/aggregates?namespace=` runs fixed PromQL instant queries (pod RX/TX, optional Cilium/Hubble series when scraped).

> Some volume/network attach actions are advisory and may require a VM spec update to take full effect; service-mesh (Istio/Linkerd) detection is heuristic from namespace labels.

## 6. Backup, Snapshots & Disaster Recovery

_Protect VMs with scheduled snapshots and Velero-backed backup and restore._

- **VM Snapshots** — Snapshot a VM and restore it from a point-in-time snapshot using KubeVirt snapshot CRs. — _Roll back a VM in seconds after a bad change._
  - **How:** Web: VM detail snapshot/restore actions. REST: `POST /api/v1/vms/{id}/snapshot` with `{name,description}`. CLI: `rgn snapshots`. kubectl: KubeVirt `VirtualMachineSnapshot` / `VirtualMachineRestore` CRs.
- **Snapshot Schedules** — Cron-based snapshot schedules with retention, executed by a leader-elected background worker. — _Automate protection so backups never depend on memory._
  - **How:** Web: Platform -> Snapshot schedules (cron + retention). REST: `GET/POST /api/v1/snapshot-schedules`, `GET/PUT/DELETE /api/v1/snapshot-schedules/{id}`; executed by a leader-elected background worker.
- **Velero Backup Policies** — Define S3 backup policies (endpoint, bucket, cron, retention) that sync to Velero Schedule CRs. — _Back up VMs to object storage on a schedule._
  - **How:** Web: Platform -> Backups. REST: `GET/POST /api/v1/backups/policies`, `POST /api/v1/backups/policies/sync-velero`, `POST /api/v1/backups/policies/{id}/trigger`, hint at `/backups/policies/{id}/manifest-hint`. Syncs to Velero `Schedule` CRs (you provision Velero + the S3 bucket).
- **Restore & DR Readiness** — List backups and restores, trigger a restore, and view a disaster-recovery readiness status. — _Know your recovery posture before you need it._
  - **How:** Web: Platform -> Backups. REST: `GET /api/v1/backups/velero` (backups), `GET /api/v1/backups/velero/restores`, `POST /api/v1/backups/velero/restore`, DR posture via `GET /api/v1/backups/dr/status`.

> Ragnarok orchestrates Velero and KubeVirt CRs but does not host backup storage — you provision the S3 bucket, BackupStorageLocation, and Velero itself.

## 7. Confidential Computing

_Run hardware-attested VMs on SEV-SNP and TDX with trust scoring and attest-gated secrets._

- **Confidential VMs** — Create SEV-SNP / TDX VMs with vTPM, encrypted state, UEFI firmware, and TEE node selectors from the wizard. — _Run sensitive workloads in hardware-isolated enclaves._
  - **How:** Web: Create-VM wizard confidential options (SEV-SNP/TDX, vTPM, encrypted state, UEFI, TEE node selectors). REST: `POST /api/v1/vms` with confidential fields; capabilities via `GET /api/v1/confidential/capabilities`. kubectl: a `VirtualMachine` with `launchSecurity` (SEV/TDX).
- **Attestation & Verification** — Ingest guest attestation reports, verify them, and explain the verdict per VM. — _Prove a VM is running trusted, unmodified code._
  - **How:** REST: `POST /api/v1/confidential/attestation/verify`, status `GET /api/v1/confidential/attestation/{vm_id}/status`, verdict reasoning `GET /api/v1/confidential/attestation/{vm_id}/explain`; export/relay via `/confidential/attestation-export`. Surfaced on the VM Overview trust card.
- **Trust Scoring & Enforcement** — Composite per-VM and fleet trust scores with policy validate, enforce, and automatic quarantine of failing VMs. — _Continuously police the trust posture of your fleet._
  - **How:** Web: Confidential hub trust view. REST: `GET /api/v1/confidential/trust-scores`, `GET /api/v1/confidential/trust-score/{id}`, `POST /api/v1/confidential/trust/enforce`, `/trust/evaluate`, `/trust/quarantine`, policy check `POST /api/v1/confidential/trust-policy/validate`.
- **Attest-Gated Secrets** — Release secrets from Vault only after a VM passes attestation; failed attestation revokes pending releases. — _Ensure secrets only ever reach verified machines._
  - **How:** REST: `POST /api/v1/confidential/secrets/release` (releases from Vault only after attestation passes), status `GET /api/v1/confidential/secrets/{vm_id}/status`; failed attestation revokes pending releases.
- **Kata / Confidential Containers** — Create and manage Kata/CoCo workloads on runtime pools, with catalog, init-data, inventory, and preflight checks. — _Extend confidential isolation to container workloads._
  - **How:** REST: `GET/POST /api/v1/confidential/kata/workloads`, catalog `/kata/catalog`, templates `/kata/templates`, preflight `/kata/preflight`, init-data `/kata/init-data/generate` + `/validate`, inventory `/kata/inventory`, hotplug `/kata/hotplug`.
- **Runtime Pools & Governance** — Define TEE runtime pools, trust domains, and namespace-to-pool bindings with a scheduler admission webhook. — _Enforce where confidential workloads are allowed to land._
  - **How:** Web: Confidential governance. REST: `GET/POST /api/v1/confidential/runtime-pools`, `GET/PUT/DELETE /api/v1/confidential/runtime-pools/{name}`, scheduler admission `POST /api/v1/confidential/scheduler/admit` + `/admit-webhook`. kubectl: `RuntimePool` CR (also managed by the operator).
- **Sovereign & Offline Mode** — Region-lock placement and run air-gapped offline attestation for sovereign deployments. — _Meet data-residency and air-gap mandates._
  - **How:** REST: `GET /api/v1/confidential/sovereign/status` (region-lock placement), air-gapped attestation via `/confidential/attestation-export` and GuestKit offline inspection (`/confidential/guestkit/inspect`, `/guestkit/batch`).
- **Measured Image Catalog** — Sign disk images with cosign, maintain a measured-image catalog, and run GuestKit offline inspection. — _Build a verifiable supply chain for VM images._
  - **How:** REST: `GET /api/v1/confidential/images` (measured-image catalog), sign with cosign via `POST /api/v1/confidential/images/sign` and `/confidential/image-signing`; offline inspection with GuestKit (`/confidential/guestkit/inspect`).

> Confidential computing pairs with the Axiom trust fabric in composite deployments; SPIRE/SPIFFE federation, GPU TEE pools, and firmware inventory are included. Ragnarok never invents attestation verdicts — it displays facts from the attestation APIs.

## 8. Security, Identity & Governance

_Enterprise authentication, fine-grained RBAC, quotas, and a full audit trail._

- **Flexible Authentication** — JWT login with local bcrypt users, LDAP directory auth, and OIDC single sign-on with group-to-role mapping. — _Plug into the identity provider you already run._
  - **How:** REST: `POST /api/v1/auth/login` (local / LDAP), OIDC code exchange `POST /api/v1/auth/oidc/token`, refresh `POST /api/v1/auth/refresh`, permissions `GET /api/v1/auth/permissions`. Group-to-role mapping via `RAGNAROK_OIDC_*_GROUPS`. Operators: [OIDC.md](OIDC.md) (`--with-oidc`, IdP proxy).
- **Multi-Factor Auth (TOTP)** — TOTP-based MFA with QR setup, one-time backup codes, and org-level require-MFA policy. — _Add a second factor to protect admin access._
  - **How:** Web: Settings -> MFA (QR setup, backup codes). REST: `POST /api/v1/auth/mfa/setup`, `/mfa/confirm`, `/mfa/disable`, `GET /api/v1/auth/mfa/status`, `POST /api/v1/auth/mfa/backup-codes`; org-level require-MFA policy in security settings.
- **Session Management** — Access and refresh tokens with session IDs; list and revoke your own or (as admin) any session. — _Cut off compromised sessions instantly._
  - **How:** Web: Settings -> sessions. REST: `GET /api/v1/auth/sessions` (list your own), `POST /api/v1/auth/sessions/revoke`, admin revoke any user via `.../auth/sessions/user/{username}`.
- **Fine-Grained RBAC** — Three built-in roles plus 18 granular permissions, custom roles, and per-user extra permissions. — _Grant exactly the access each person needs — no more._
  - **How:** Web: Admin RBAC screens. REST: `GET /api/v1/rbac/matrix`, `GET/POST /api/v1/rbac/custom-roles`, `PUT/DELETE /api/v1/rbac/custom-roles/{id}`, effective perms `GET /api/v1/auth/permissions` (3 built-in roles + 18 granular permissions + per-user extras).
- **Namespace Multi-Tenancy** — Scope users to allowed namespaces so tenants only see and touch their own workloads. — _Safely share one cluster across teams._
  - **How:** Web: user admin assigns allowed namespaces. REST: `GET /api/v1/namespaces`; scope users via `/api/v1/users`; requests are filtered to a user's allowed namespaces and VM IDs are addressed as `namespace/name`.
- **Resource Quotas** — Per-namespace or per-user caps on VMs, CPU, memory, storage, and confidential resources, enforced at create time. — _Prevent runaway consumption before it happens._
  - **How:** Web: Platform -> Quotas (per-namespace or per-user caps). REST: `GET/POST /api/v1/quotas`, `GET/PUT/DELETE /api/v1/quotas/{id}`; enforced at VM create time.
- **Audit Log & SIEM Export** — Every mutation is logged with user, action, resource, and correlation ID, with NDJSON export for SIEM. — _Answer "who changed what" and feed your compliance pipeline._
  - **How:** Web: audit view. REST: `GET /api/v1/audit?limit=100&offset=0` (every POST/PUT/DELETE with user, action, resource, request-id); NDJSON export for SIEM ingestion.
- **Rate Limiting** — Per-IP sliding-window rate limiting on the API and login endpoint with backpressure under load. — _Shield the control plane from abuse and brute force._
  - **How:** Infrastructure middleware: per-IP sliding window (global 120 req/60s, configurable via `RAGNAROK_RATE_LIMIT_PER_MINUTE`; login adds 10 attempts/60s). Returns HTTP 429 `RATE_LIMITED` when exceeded — no configuration endpoint.

## 9. Multi-Cluster & GitOps

_Manage many clusters from one pane and reconcile VMs from Git._

- **Multi-Cluster Registry** — Register clusters with their kubeconfigs and target any of them per request via an X-Cluster-Id header. — _Operate a whole estate from a single dashboard._
  - **How:** Web: Platform -> Clusters. REST: `GET/POST /api/v1/clusters`, `GET/PUT/DELETE /api/v1/clusters/{id}`; target any registered cluster per request with the `X-Cluster-Id` header.
- **Cluster Health Probes** — Check reachability, node count, and KubeVirt detection for each registered cluster. — _Spot an unhealthy cluster before your users do._
  - **How:** Web: Clusters view health badges. REST: `GET /api/v1/clusters/{id}/health` reports reachability, node count, and KubeVirt detection.
- **Flux & Argo CD Integration** — Register Git repos, probe Flux GitRepository or Argo CD Application sync status, and view sync history. — _See your GitOps state alongside your VMs._
  - **How:** Web: Platform -> GitOps. REST: `GET/POST /api/v1/gitops/repositories`, sync status `GET /api/v1/gitops/repositories/{id}/sync-status`, history `/sync-log` (probes Flux `GitRepository` or Argo CD `Application`).
- **Git-as-Source VM Reconcile** — Clone a repo, discover VM manifests, apply them with dry-run and prune, and report drift (in-git / in-cluster / in-sync). — _Keep VMs continuously reconciled to their declared state._
  - **How:** REST: `POST /api/v1/gitops/repositories/{id}/reconcile` (clone, discover VM manifests, apply with dry-run/prune), drift `GET /api/v1/gitops/repositories/{id}/drift`, manifests `/manifests`, `/vm-reconcile-log`. CLI: `rgn gitops`.

## 10. Observability & Monitoring

_Metrics, dashboards, incidents, and alerts wired into the tools you already use._

- **Prometheus Metrics** — Per-VM and cluster metrics from Prometheus queries, plus app metrics (requests, latency, errors) at /metrics. — _Monitor VMs and the platform itself with standard tooling._
  - **How:** Web: VM Metrics tab and Dashboard. REST: `GET /api/v1/vms/{id}/metrics` (per-VM, with optional time range), `GET /api/v1/metrics/cluster`; app-level metrics scraped from unauthenticated `GET /metrics`.
- **Grafana Integration** — Embed or link Grafana dashboards from Settings and Platform, with sample dashboards included. — _Keep your rich dashboards one click away._
  - **How:** Web: Settings and Platform expose Grafana links/embeds when a dashboard URL is configured; sample dashboards ship under docs/grafana. Configured via the Grafana URL setting.
- **Incident Detection** — Correlates node and storage failures into a fleet health summary and active-incident view. — _Turn scattered symptoms into a single actionable incident._
  - **How:** Web: `/incidents` and Dashboard health summary. REST: `GET /api/v1/incidents` correlates node/storage failures into a fleet health summary and active-incident list.
- **Notification Channels** — Route event-driven alerts to Slack, PagerDuty, or generic webhooks, with per-channel event filtering and test sends. — _Get the right alert to the right team, everywhere._
  - **How:** Web: Settings -> Notifications. REST: `GET/POST /api/v1/notifications/channels`, `GET/PUT/DELETE /api/v1/notifications/channels/{id}`, test send `POST /api/v1/notifications/channels/{id}/test` (Slack, PagerDuty, generic webhook with per-channel event filtering).
- **Live Event Stream** — A real-time Server-Sent-Events stream of platform events and audit activity. — _Watch your infrastructure change in real time._
  - **How:** REST: SSE `GET /api/v1/events/stream` streams platform events and audit activity in real time; consumed by the dashboard live feed.
- **Security & Compliance Scans** — Heuristic per-VM and cluster security posture scoring with a SOC2-style compliance report export. — _Get a quick read on hardening gaps and compliance status._
  - **How:** Web: `/security` view. REST: `GET /api/v1/vms/{id}/security` (per-VM score/grade/findings), `GET /api/v1/security/report` (cluster aggregate + SOC2-style compliance export).

## 11. Automation & Integrations

_Drive Ragnarok from your terminal, IDE, IaC, and code._

- **rgn CLI** — A Rust CLI covering VMs, clusters, templates, backups, gitops, quotas, users, snapshots, NLP parsing, confidential ops, and audit. — _Script and automate everything from the command line._
  - **How:** Install the `rgn` binary, export `RAGNAROK_TOKEN=`, then run subcommands: `rgn vms|clusters|templates|gitops|quotas|users|snapshots|nlp|confidential|audit ...` (e.g. `rgn vms create web-01 --cpu 2 --memory 4Gi`). Talks to the same `/api/v1` REST API.
- **VS Code Extension** — A VMs tree view with inline start/stop, health checks, and deep links to the Confidential and Intelligence hubs. — _Manage VMs without leaving your editor._
  - **How:** Install the extension from the `vscode/` directory; it adds a VMs tree view with inline start/stop, health checks, and deep links into the Confidential and Intelligence hubs. Point it at your Ragnarok API URL + token.
- **Terraform Provider** — Manage ragnarok_vm and ragnarok_template resources as code via the published Terraform provider. — _Declare VMs in the same IaC you use for everything else._
  - **How:** Declare `ragnarok_vm` and `ragnarok_template` resources and `terraform apply`; configure the provider with the API endpoint and token. See docs/TERRAFORM.md.
- **Language SDKs** — Go, Python, and TypeScript clients — the TypeScript client is generated from OpenAPI for full API coverage. — _Integrate Ragnarok into apps in your language of choice._
  - **How:** Use the Go, Python, or TypeScript clients under `sdk/` (the TypeScript client is generated from OpenAPI for full coverage; Go/Python are read-mostly). Configure base URL + bearer token.
- **Ansible Collection** — The zyvor.ragnarok collection manages RuntimePool and RagnarokInstance CRs and installs the confidential fabric. — _Automate platform rollout with your existing Ansible workflows._
  - **How:** Use the `zyvor.ragnarok` collection (under `ansible/`) to manage `RuntimePool` and `RagnarokInstance` CRs and install the confidential fabric; run via `ansible-playbook`.
- **API Playground** — An in-app playground for issuing authenticated requests against a live instance, backed by an OpenAPI spec. — _Explore and test the API without external tooling._
  - **How:** Web only: open `/playground` in the dashboard to issue authenticated requests against the live instance, backed by the OpenAPI spec (docs/openapi.yaml).
- **gRPC Gateway** — An optional tonic gRPC server exposing health, phase catalog, and VM listing for automation clients. — _Wire high-performance clients alongside REST._
  - **How:** Optional tonic gRPC server (enabled in deployment config) exposing health, phase catalog, and VM listing for high-performance automation clients; REST remains the full API surface.

> SDK coverage varies: the generated TypeScript client is the most complete, while the Go and Python SDKs are read-mostly. The gRPC surface is intentionally minimal — REST remains the full API.

## 12. Deployment & Operations

_Install with Helm, scale with HPAs, and choose the database that fits._

- **Helm & Kustomize Install** — Install via the Helm chart (local or OCI registry) or raw Kustomize overlays, with a Kubernetes operator option. — _Deploy the way your platform team already works._
  - **How:** Helm: `helm install ragnarok ./charts/ragnarok --namespace ragnarok --create-namespace --set security.jwtSecret=...` (local or OCI chart). Kustomize: `kubectl apply -k k8s/overlays/prod`. A Kubernetes operator install is also available.
- **HA & Autoscaling** — Multi-replica backend with HPAs, PodDisruptionBudgets, anti-affinity, and graceful shutdown. — _Keep the control plane available under load and during upgrades._
  - **How:** Configured through Helm values: multi-replica backend with HorizontalPodAutoscalers, PodDisruptionBudgets, anti-affinity, and graceful shutdown (`RAGNAROK_SHUTDOWN_TIMEOUT`). See docs/PERFORMANCE_POSTGRES_HA.md.
- **SQLite or PostgreSQL** — Run on embedded SQLite for dev or PostgreSQL for production, with automatic schema migrations on startup. — _Start simple and scale the datastore when you need to._
  - **How:** Set the datastore via `DATABASE_URL` (env) or chart `backend.database.url` — `sqlite:...` for dev or `postgres://...` for production; schema migrations run automatically on startup.
- **Kubernetes Operator** — RagnarokInstance and RuntimePool CRDs reconcile deployments and TEE node pools with status conditions. — _Manage the platform itself declaratively._
  - **How:** kubectl: apply `RagnarokInstance` and `RuntimePool` CRs; the operator reconciles the deployment and TEE node pools and reports status conditions. Also drivable via the Ansible collection.
- **Secrets & Hardening** — Sealed Secrets and External Secrets Operator support, non-root pods, dropped capabilities, seccomp, and optional TLS. — _Meet production security baselines out of the box._
  - **How:** Supply secrets via Sealed Secrets or External Secrets Operator (docs/EXTERNAL_SECRETS_SETUP.md); pods run non-root with dropped capabilities, seccomp, and optional TLS (docs/SECURITY-HARDENING.md).
- **Upgrades & Rollback** — Rolling upgrades via Helm or image bump, auto-run migrations, and documented rollback with DB restore. — _Move to new versions with a clear back-out plan._
  - **How:** Rolling upgrade via `helm upgrade ragnarok ./charts/ragnarok` or an image bump; migrations auto-run on startup. Documented rollback with DB restore in docs/UPGRADE.md.

> Ragnarok requires a Kubernetes 1.28+ cluster with KubeVirt installed; it does not install KubeVirt for you. The frontend is disabled by default in the chart and the bundled PostgreSQL is a single primary — true HA needs an external Postgres operator.

## 13. Platform Ecosystem

_A broad catalog of advisory engines and vertical extensions on top of the core platform._

- **Multi-Cloud Inventory** — Aggregate AWS, Azure, and GCP inventory with database sync for a cross-cloud view. — _See resources beyond your KubeVirt cluster in one place._
  - **How:** Web: ecosystem inventory view. REST: `POST /api/v1/platform/multicloud/sync/live` aggregates AWS/Azure/GCP inventory into the database for a cross-cloud view. (Advisory — carries a shipped/scaffold status.)
- **Template & Plugin Marketplaces** — Curated and community-published template and plugin catalogs with ratings. — _Reuse proven building blocks instead of starting from scratch._
  - **How:** Web: marketplace browser. REST: `GET /api/v1/templates/marketplace`, `GET /api/v1/templates/community`, plus plugin registry `GET/POST /api/v1/plugins`, `POST /api/v1/plugins/{id}/toggle`.
- **Cross-Cluster Optimizer** — Advisory placement recommendations across your registered clusters. — _Rebalance workloads for better utilization._
  - **How:** Web: ecosystem optimizer panel — advisory placement recommendations across registered clusters (from the multi-cluster registry). Advisory output labeled by derivation; no mutation endpoint.
- **Edge Cluster Registry** — Register and track edge clusters with latency mapping. — _Extend visibility to the edge of your estate._
  - **How:** Web: ecosystem edge view — register and track edge clusters with latency mapping. Advisory/scaffold; managed alongside the multi-cluster registry.
- **Compliance Automation** — Generate a SOC2-style compliance checklist from security and confidential audit signals. — _Produce audit-ready reports on demand._
  - **How:** Web: compliance report export. REST: `GET /api/v1/security/report` feeds a SOC2-style checklist generated from security and confidential audit signals. Advisory report, not enforcement.

> The ecosystem catalog spans a large phased roadmap (phases 16–890). Many entries — including industry verticals such as telco/5G, energy grid, and finance — are advisory, scaffold, or stubbed rather than fully actionable infrastructure control. Each carries an explicit shipped / scaffold / planned status.

## Getting started

1. **Prepare a KubeVirt cluster** — Have a Kubernetes 1.28+ cluster with KubeVirt installed, plus kubectl and Helm 3.x (Prometheus optional for metrics).
2. **Install with Helm** — Run helm install ragnarok ./charts/ragnarok --namespace ragnarok --create-namespace with a generated JWT secret and database URL.
3. **Open the dashboard** — Port-forward the frontend service and sign in with your deployment's admin credentials.
4. **Create your first VM** — Use the wizard, describe it in natural language on the AI dashboard, or run rgn vms create web-01 --cpu 2 --memory 4Gi.
5. **Connect your AI provider** — In Settings, Admin, AI Providers, add OpenAI, Anthropic, or a local Ollama endpoint to unlock full Zyra narratives (heuristics work without one).

> **Good to know:** Ragnarok's AI and intelligence features are deterministic-first: collectors and engines compute facts using heuristics, statistics, and learned baselines, while an optional LLM only synthesizes the narrative. This is not trained/reinforcement-learning ML. Most intelligence outputs are advisory and labeled by how they were derived; only explicit apply/execute/heal actions mutate infrastructure, and Zyra actions require human approval. Some capabilities are advisory or emit manifests you apply yourself (Forklift import, Velero wiring, storage-class hints). Ragnarok requires an existing KubeVirt cluster and external storage/Velero for backups. Evaluation requires a signed `trial.token` (Ed25519 JWT) beside the binary or via `RAGNAROK_TRIAL_TOKEN` / Helm `license.key`; after expiry, email sales@zyvor.dev for a renewed token. Portions of the phase 16–890 ecosystem catalog are scaffold or planned, not fully shipped.

---
_Ragnarok is developed by ZyvorAI Labs. Contact **info@zyvor.dev** · Proprietary & Confidential._
