// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Ephemera disposable VMs — a third, parallel workload type alongside
//! KubeVirt (`confidential::kubevirt`) and Kata (`confidential::kata_*`).
//!
//! Unlike Kata, `DisposableVm` CRs never touch the Pod/CRI pipeline: no
//! RuntimeClass, no containerd shim, no Pod objects. Each CR maps directly
//! to a raw VM process on the node named in `spec.node`, driven by a
//! per-node `ephemera-kube` operator running outside this backend (see the
//! sibling Ephemera repo's `deploy/k8s/` for how that operator is deployed
//! as a DaemonSet). This module only creates/reads/deletes the CRs and
//! reports their `status.phase` — it has no involvement in provisioning the
//! underlying VM itself.
//!
//! Deliberately not nested under `confidential/`: that module is scoped to
//! TEE/attestation/governance concerns which don't apply here.

pub mod node_pool;
pub mod workload;
