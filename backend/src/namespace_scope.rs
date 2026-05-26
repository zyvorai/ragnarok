// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Namespace scope for cluster-wide vs multi-namespace Kubernetes list operations.

/// Which Kubernetes namespaces to include when listing resources.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NamespaceScope {
    /// All namespaces (admin / cluster-scoped RBAC).
    ClusterWide,
    /// One or more explicit namespaces.
    Namespaces(Vec<String>),
}

/// Back-compat alias used during migration from VmListScope.
pub type VmListScope = NamespaceScope;

const SYSTEM_NAMESPACES: &[&str] = &[
    "kube-system",
    "kube-public",
    "kube-node-lease",
    "kubevirt",
];

/// When listing cluster-wide, optionally skip noisy system namespaces.
pub fn include_namespace(ns: &str, scope: &NamespaceScope) -> bool {
    match scope {
        NamespaceScope::ClusterWide => !SYSTEM_NAMESPACES.contains(&ns),
        NamespaceScope::Namespaces(allowed) => allowed.iter().any(|a| a == ns),
    }
}
