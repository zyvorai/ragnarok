# Ragnarok — Feature Guide

> **The AI-powered VM management platform for Kubernetes.**

Ragnarok is a unified control plane for KubeVirt virtual machines on Kubernetes, pairing a beautiful React dashboard with a fast Rust API, a KubeVirt operator, and an embedded AI operations layer. Provision VMs from templates or plain English, watch an AI copilot correlate incidents and propose fixes, track costs, and run hardware-attested confidential workloads — all from one interface. It ships with a CLI, SDKs, Terraform/Ansible tooling, and Helm-based install, and degrades gracefully offline where AI providers are absent.

**40+** REST API route groups · **7** specialist AI agents · **3** LLM providers supported · **26** dashboard views · **3** language SDKs

This is the customer-facing feature reference. A print-ready PDF of the same content sits alongside this file. Generated from the product's actual capabilities.

## Contents

1. [Virtual Machine Lifecycle](#1-virtual-machine-lifecycle)
2. [Zeus AI Assistant](#2-zeus-ai-assistant)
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
- **Full Lifecycle Control** — Start, stop, restart, pause, resume, clone, and delete VMs, all namespace-scoped to your access. — _Manage the entire VM lifecycle from one console._
- **Bulk Operations** — Select up to 100 VMs and start, stop, restart, delete, or migrate them in parallel from a multi-select bar. — _Operate fleets in seconds instead of one VM at a time._
- **Live Hardware Editing** — Adjust CPU cores and memory, add or remove NICs, and hot-plug or hot-unplug disks on running VMs. — _Resize and re-wire workloads without rebuilding them._
- **Web Console (VNC & Serial)** — Open VNC graphical and serial text consoles directly in the browser over WebSocket. — _Reach any VM's screen or shell without a jump host._
- **Templates & Save-as-Template** — Curate reusable VM specs, capture an existing VM's spec as a template, and provision from the catalog. — _Standardize provisioning and cut drift across teams._
- **Disk Image Import** — Import VMs from an HTTP/HTTPS disk-image URL via a CDI DataVolume, with example Forklift/MTV manifests for larger migrations. — _Bring existing images into KubeVirt quickly._
- **SSH Key Injection** — Manage per-user SSH keys and inject them into VMs through cloud-init. — _Get secure, password-free access to new machines on first boot._

> VMs are addressed as namespace/name and every action respects your Kubernetes RBAC scope.

## 2. Zeus AI Assistant

_A context-aware, multi-agent infrastructure copilot with approval-gated actions._

- **Ask Zeus** — Chat with a persistent, context-aware assistant in a threaded session, with streaming token responses over SSE. — _Get grounded answers about your infrastructure in plain language._
- **Specialist Agent Routing** — Questions auto-route to one of seven specialists — Architect, DevOps, Kubernetes, Security, SRE, Cost Optimizer, or AI Engineer — with manual override. — _Every question is answered with the right expertise._
- **Bring Your Own LLM** — Configure OpenAI, Azure/OpenAI-compatible, Anthropic Claude, or local Ollama providers, with API keys encrypted at rest and health tests. — _Use the model you trust — cloud or fully local._
- **Approval-Gated Actions** — Zeus proposes remediations to an action queue that a human must approve before it executes VM start/stop/restart. — _Keep humans in control of every change AI suggests._
- **Natural-Language Provisioning** — Describe a VM in English ("Ubuntu 22.04, 4GB RAM, 2 cores, named web-01") and get a structured spec back. — _Provision at the speed of thought — or fall back to heuristics offline._
- **Proactive Insight Cards** — A persistent Zeus Rail and contextual cards surface insights on the dashboard, VM detail, and incident pages. — _See what needs attention before you go looking._

> Deterministic-first: collectors and engines compute the facts; the LLM only synthesizes the narrative and is instructed never to invent metrics.

## 3. Operational Intelligence & Healing

_Collectors gather facts, engines rank hypotheses, and every recommendation is labeled and explainable._

- **Ops Copilot & Root-Cause Analysis** — Correlates events, pods, nodes, and storage into ranked hypotheses with confidence scores and explainable actions. — _Cut incident triage from hours to minutes._
- **Incident Correlation Graph** — A war-room view that links related failures across the cluster into a single correlation graph. — _See the blast radius of an incident at a glance._
- **Auto-Healer** — Rule-based remediation for common VM issues — auto-restart with retry limits and scaling hints. — _Recover from routine faults without paging a human._
- **Capacity Forecasting** — Projects cluster resource exhaustion using exponential-smoothing extrapolation on collected metrics. — _Add capacity before you run out, not after._
- **Anomaly Detection** — Flags outlier VM behavior against per-VM learned baselines and statistical thresholds. — _Catch drift and misbehavior early._
- **Digital-Twin What-If** — Simulate VM performance and placement scenarios before you commit changes. — _Test decisions safely before they hit production._
- **Migration Risk Assessment** — Scores the risk of a live migration, surfacing blockers including confidential-VM trust gates. — _Move workloads with eyes open._

> Every signal carries an honesty label — learned, correlated, heuristic, or llm_assisted — so you always know how a conclusion was reached.

## 4. Cost & FinOps

_Track spend and surface rightsizing opportunities across your VM fleet._

- **Cost Summary & Rollups** — Estimate per-VM and cluster cost from CPU/memory allocation and usage patterns. — _See where your infrastructure budget actually goes._
- **Rightsizing Recommendations** — Surfaces idle and oversized VMs with advisory resize suggestions you choose to apply. — _Reclaim wasted spend on over-provisioned machines._
- **Cost Trend & Forecast** — Projects spend trends over time to anticipate budget pressure. — _Plan ahead instead of reacting to the bill._

> Cost is a heuristic model based on resource allocation; trend lines may use simulated growth when billing history is unavailable. For production FinOps, pair it with your cloud billing exports.

## 5. Storage & Networking

_Manage the volumes and networks your VMs depend on, with observability built in._

- **Volume Management** — List, create, and attach or detach PVCs to VMs with validated size and storage class. — _Provision storage for VMs without leaving the console._
- **Storage Intelligence** — Track volume health and snapshot lineage, with heuristic StorageClass recommendations. — _Understand and optimize how your VMs consume storage._
- **Network Attachments** — List NetworkAttachmentDefinitions and attach or detach secondary networks to VMs. — _Wire multi-network VMs from the UI._
- **Network Policies** — Full CRUD for Kubernetes NetworkPolicies and Cilium policies, with server-side dry-run and simulate. — _Author and validate segmentation before you apply it._
- **IPAM Visibility** — Read-only view of VMI interface IPs, Service ClusterIPs, and best-effort MetalLB pools. — _Answer "what IP is this VM using?" instantly._
- **Network Observability** — Pod traffic aggregates with optional Cilium/Hubble series when those exporters are scraped. — _Spot noisy or unexpected traffic across the fleet._

> Some volume/network attach actions are advisory and may require a VM spec update to take full effect; service-mesh (Istio/Linkerd) detection is heuristic from namespace labels.

## 6. Backup, Snapshots & Disaster Recovery

_Protect VMs with scheduled snapshots and Velero-backed backup and restore._

- **VM Snapshots** — Snapshot a VM and restore it from a point-in-time snapshot using KubeVirt snapshot CRs. — _Roll back a VM in seconds after a bad change._
- **Snapshot Schedules** — Cron-based snapshot schedules with retention, executed by a leader-elected background worker. — _Automate protection so backups never depend on memory._
- **Velero Backup Policies** — Define S3 backup policies (endpoint, bucket, cron, retention) that sync to Velero Schedule CRs. — _Back up VMs to object storage on a schedule._
- **Restore & DR Readiness** — List backups and restores, trigger a restore, and view a disaster-recovery readiness status. — _Know your recovery posture before you need it._

> Ragnarok orchestrates Velero and KubeVirt CRs but does not host backup storage — you provision the S3 bucket, BackupStorageLocation, and Velero itself.

## 7. Confidential Computing

_Run hardware-attested VMs on SEV-SNP and TDX with trust scoring and attest-gated secrets._

- **Confidential VMs** — Create SEV-SNP / TDX VMs with vTPM, encrypted state, UEFI firmware, and TEE node selectors from the wizard. — _Run sensitive workloads in hardware-isolated enclaves._
- **Attestation & Verification** — Ingest guest attestation reports, verify them, and explain the verdict per VM. — _Prove a VM is running trusted, unmodified code._
- **Trust Scoring & Enforcement** — Composite per-VM and fleet trust scores with policy validate, enforce, and automatic quarantine of failing VMs. — _Continuously police the trust posture of your fleet._
- **Attest-Gated Secrets** — Release secrets from Vault only after a VM passes attestation; failed attestation revokes pending releases. — _Ensure secrets only ever reach verified machines._
- **Kata / Confidential Containers** — Create and manage Kata/CoCo workloads on runtime pools, with catalog, init-data, inventory, and preflight checks. — _Extend confidential isolation to container workloads._
- **Runtime Pools & Governance** — Define TEE runtime pools, trust domains, and namespace-to-pool bindings with a scheduler admission webhook. — _Enforce where confidential workloads are allowed to land._
- **Sovereign & Offline Mode** — Region-lock placement and run air-gapped offline attestation for sovereign deployments. — _Meet data-residency and air-gap mandates._
- **Measured Image Catalog** — Sign disk images with cosign, maintain a measured-image catalog, and run GuestKit offline inspection. — _Build a verifiable supply chain for VM images._

> Confidential computing pairs with the Aether trust fabric in composite deployments; SPIRE/SPIFFE federation, GPU TEE pools, and firmware inventory are included. Ragnarok never invents attestation verdicts — it displays facts from the attestation APIs.

## 8. Security, Identity & Governance

_Enterprise authentication, fine-grained RBAC, quotas, and a full audit trail._

- **Flexible Authentication** — JWT login with local bcrypt users, LDAP directory auth, and OIDC single sign-on with group-to-role mapping. — _Plug into the identity provider you already run._
- **Multi-Factor Auth (TOTP)** — TOTP-based MFA with QR setup, one-time backup codes, and org-level require-MFA policy. — _Add a second factor to protect admin access._
- **Session Management** — Access and refresh tokens with session IDs; list and revoke your own or (as admin) any session. — _Cut off compromised sessions instantly._
- **Fine-Grained RBAC** — Three built-in roles plus 18 granular permissions, custom roles, and per-user extra permissions. — _Grant exactly the access each person needs — no more._
- **Namespace Multi-Tenancy** — Scope users to allowed namespaces so tenants only see and touch their own workloads. — _Safely share one cluster across teams._
- **Resource Quotas** — Per-namespace or per-user caps on VMs, CPU, memory, storage, and confidential resources, enforced at create time. — _Prevent runaway consumption before it happens._
- **Audit Log & SIEM Export** — Every mutation is logged with user, action, resource, and correlation ID, with NDJSON export for SIEM. — _Answer "who changed what" and feed your compliance pipeline._
- **Rate Limiting** — Per-IP sliding-window rate limiting on the API and login endpoint with backpressure under load. — _Shield the control plane from abuse and brute force._

## 9. Multi-Cluster & GitOps

_Manage many clusters from one pane and reconcile VMs from Git._

- **Multi-Cluster Registry** — Register clusters with their kubeconfigs and target any of them per request via an X-Cluster-Id header. — _Operate a whole estate from a single dashboard._
- **Cluster Health Probes** — Check reachability, node count, and KubeVirt detection for each registered cluster. — _Spot an unhealthy cluster before your users do._
- **Flux & Argo CD Integration** — Register Git repos, probe Flux GitRepository or Argo CD Application sync status, and view sync history. — _See your GitOps state alongside your VMs._
- **Git-as-Source VM Reconcile** — Clone a repo, discover VM manifests, apply them with dry-run and prune, and report drift (in-git / in-cluster / in-sync). — _Keep VMs continuously reconciled to their declared state._

## 10. Observability & Monitoring

_Metrics, dashboards, incidents, and alerts wired into the tools you already use._

- **Prometheus Metrics** — Per-VM and cluster metrics from Prometheus queries, plus app metrics (requests, latency, errors) at /metrics. — _Monitor VMs and the platform itself with standard tooling._
- **Grafana Integration** — Embed or link Grafana dashboards from Settings and Platform, with sample dashboards included. — _Keep your rich dashboards one click away._
- **Incident Detection** — Correlates node and storage failures into a fleet health summary and active-incident view. — _Turn scattered symptoms into a single actionable incident._
- **Notification Channels** — Route event-driven alerts to Slack, PagerDuty, or generic webhooks, with per-channel event filtering and test sends. — _Get the right alert to the right team, everywhere._
- **Live Event Stream** — A real-time Server-Sent-Events stream of platform events and audit activity. — _Watch your infrastructure change in real time._
- **Security & Compliance Scans** — Heuristic per-VM and cluster security posture scoring with a SOC2-style compliance report export. — _Get a quick read on hardening gaps and compliance status._

## 11. Automation & Integrations

_Drive Ragnarok from your terminal, IDE, IaC, and code._

- **rgn CLI** — A Rust CLI covering VMs, clusters, templates, backups, gitops, quotas, users, snapshots, NLP parsing, confidential ops, and audit. — _Script and automate everything from the command line._
- **VS Code Extension** — A VMs tree view with inline start/stop, health checks, and deep links to the Confidential and Intelligence hubs. — _Manage VMs without leaving your editor._
- **Terraform Provider** — Manage ragnarok_vm and ragnarok_template resources as code via the published Terraform provider. — _Declare VMs in the same IaC you use for everything else._
- **Language SDKs** — Go, Python, and TypeScript clients — the TypeScript client is generated from OpenAPI for full API coverage. — _Integrate Ragnarok into apps in your language of choice._
- **Ansible Collection** — The zyvor.ragnarok collection manages RuntimePool and RagnarokInstance CRs and installs the confidential fabric. — _Automate platform rollout with your existing Ansible workflows._
- **API Playground** — An in-app playground for issuing authenticated requests against a live instance, backed by an OpenAPI spec. — _Explore and test the API without external tooling._
- **gRPC Gateway** — An optional tonic gRPC server exposing health, phase catalog, and VM listing for automation clients. — _Wire high-performance clients alongside REST._

> SDK coverage varies: the generated TypeScript client is the most complete, while the Go and Python SDKs are read-mostly. The gRPC surface is intentionally minimal — REST remains the full API.

## 12. Deployment & Operations

_Install with Helm, scale with HPAs, and choose the database that fits._

- **Helm & Kustomize Install** — Install via the Helm chart (local or OCI registry) or raw Kustomize overlays, with a Kubernetes operator option. — _Deploy the way your platform team already works._
- **HA & Autoscaling** — Multi-replica backend with HPAs, PodDisruptionBudgets, anti-affinity, and graceful shutdown. — _Keep the control plane available under load and during upgrades._
- **SQLite or PostgreSQL** — Run on embedded SQLite for dev or PostgreSQL for production, with automatic schema migrations on startup. — _Start simple and scale the datastore when you need to._
- **Kubernetes Operator** — RagnarokInstance and RuntimePool CRDs reconcile deployments and TEE node pools with status conditions. — _Manage the platform itself declaratively._
- **Secrets & Hardening** — Sealed Secrets and External Secrets Operator support, non-root pods, dropped capabilities, seccomp, and optional TLS. — _Meet production security baselines out of the box._
- **Upgrades & Rollback** — Rolling upgrades via Helm or image bump, auto-run migrations, and documented rollback with DB restore. — _Move to new versions with a clear back-out plan._

> Ragnarok requires a Kubernetes 1.28+ cluster with KubeVirt installed; it does not install KubeVirt for you. The frontend is disabled by default in the chart and the bundled PostgreSQL is a single primary — true HA needs an external Postgres operator.

## 13. Platform Ecosystem

_A broad catalog of advisory engines and vertical extensions on top of the core platform._

- **Multi-Cloud Inventory** — Aggregate AWS, Azure, and GCP inventory with database sync for a cross-cloud view. — _See resources beyond your KubeVirt cluster in one place._
- **Template & Plugin Marketplaces** — Curated and community-published template and plugin catalogs with ratings. — _Reuse proven building blocks instead of starting from scratch._
- **Cross-Cluster Optimizer** — Advisory placement recommendations across your registered clusters. — _Rebalance workloads for better utilization._
- **Edge Cluster Registry** — Register and track edge clusters with latency mapping. — _Extend visibility to the edge of your estate._
- **Compliance Automation** — Generate a SOC2-style compliance checklist from security and confidential audit signals. — _Produce audit-ready reports on demand._

> The ecosystem catalog spans a large phased roadmap (phases 16–890). Many entries — including industry verticals such as telco/5G, energy grid, and finance — are advisory, scaffold, or stubbed rather than fully actionable infrastructure control. Each carries an explicit shipped / scaffold / planned status.

## Getting started

1. **Prepare a KubeVirt cluster** — Have a Kubernetes 1.28+ cluster with KubeVirt installed, plus kubectl and Helm 3.x (Prometheus optional for metrics).
2. **Install with Helm** — Run helm install ragnarok ./charts/ragnarok --namespace ragnarok --create-namespace with a generated JWT secret and database URL.
3. **Open the dashboard** — Port-forward the frontend service and sign in with your deployment's admin credentials.
4. **Create your first VM** — Use the wizard, describe it in natural language on the AI dashboard, or run rgn vms create web-01 --cpu 2 --memory 4Gi.
5. **Connect your AI provider** — In Settings, Admin, AI Providers, add OpenAI, Anthropic, or a local Ollama endpoint to unlock full Zeus narratives (heuristics work without one).

> **Good to know:** Ragnarok's AI and intelligence features are deterministic-first: collectors and engines compute facts using heuristics, statistics, and learned baselines, while an optional LLM only synthesizes the narrative. This is not trained/reinforcement-learning ML. Most intelligence outputs are advisory and labeled by how they were derived; only explicit apply/execute/heal actions mutate infrastructure, and Zeus actions require human approval. Some capabilities are advisory or emit manifests you apply yourself (Forklift import, Velero wiring, storage-class hints). Ragnarok requires an existing KubeVirt cluster and external storage/Velero for backups. The 30-day trial licence is documented and Helm-wired but not active in the current code. Portions of the phase 16–890 ecosystem catalog are scaffold or planned, not fully shipped.

---
_Ragnarok is developed by ZyvorAI Labs. Contact **info@zyvor.dev** · Proprietary & Confidential._
