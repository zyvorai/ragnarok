// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Scope-aware Kubernetes list helpers (cluster-wide or explicit namespaces).

use k8s_openapi::api::core::v1::{PersistentVolumeClaim, Service};
use kube::api::ListParams;
use kube::{Api, Client};

use crate::error::Result;
use crate::kube::virt::{
    self, VirtualMachine, VirtualMachineInstance, VirtualMachineInstanceMigration,
};
use crate::namespace_scope::NamespaceScope;

pub async fn list_vms(client: Client, scope: &NamespaceScope) -> Result<Vec<VirtualMachine>> {
    match scope {
        NamespaceScope::ClusterWide => {
            let items = virt::list_vms_all(client).await?;
            Ok(items
                .into_iter()
                .filter(|vm| {
                    vm.metadata
                        .namespace
                        .as_deref()
                        .map(|ns| crate::namespace_scope::include_namespace(ns, scope))
                        .unwrap_or(true)
                })
                .collect())
        }
        NamespaceScope::Namespaces(namespaces) => {
            let mut all = Vec::new();
            for ns in namespaces {
                all.extend(virt::list_vms(client.clone(), ns).await?);
            }
            Ok(all)
        }
    }
}

pub async fn list_vmis(
    client: Client,
    scope: &NamespaceScope,
) -> Result<Vec<VirtualMachineInstance>> {
    match scope {
        NamespaceScope::ClusterWide => {
            let items = virt::list_vmis_all(client).await?;
            Ok(items
                .into_iter()
                .filter(|vmi| {
                    vmi.metadata
                        .namespace
                        .as_deref()
                        .map(|ns| crate::namespace_scope::include_namespace(ns, scope))
                        .unwrap_or(true)
                })
                .collect())
        }
        NamespaceScope::Namespaces(namespaces) => {
            let mut all = Vec::new();
            for ns in namespaces {
                all.extend(virt::list_vmis(client.clone(), ns).await?);
            }
            Ok(all)
        }
    }
}

pub async fn list_migrations(
    client: Client,
    scope: &NamespaceScope,
) -> Result<Vec<VirtualMachineInstanceMigration>> {
    match scope {
        NamespaceScope::ClusterWide => {
            let items = virt::list_migrations_all(client).await?;
            Ok(items
                .into_iter()
                .filter(|m| {
                    m.metadata
                        .namespace
                        .as_deref()
                        .map(|ns| crate::namespace_scope::include_namespace(ns, scope))
                        .unwrap_or(true)
                })
                .collect())
        }
        NamespaceScope::Namespaces(namespaces) => {
            let mut all = Vec::new();
            for ns in namespaces {
                all.extend(virt::list_migrations(client.clone(), ns).await?);
            }
            Ok(all)
        }
    }
}

pub async fn list_pvcs(
    client: Client,
    scope: &NamespaceScope,
) -> Result<Vec<PersistentVolumeClaim>> {
    match scope {
        NamespaceScope::ClusterWide => {
            let api: Api<PersistentVolumeClaim> = Api::all(client);
            let list = api.list(&ListParams::default()).await?;
            Ok(list
                .items
                .into_iter()
                .filter(|pvc| {
                    pvc.metadata
                        .namespace
                        .as_deref()
                        .map(|ns| crate::namespace_scope::include_namespace(ns, scope))
                        .unwrap_or(true)
                })
                .collect())
        }
        NamespaceScope::Namespaces(namespaces) => {
            let mut all = Vec::new();
            for ns in namespaces {
                let api: Api<PersistentVolumeClaim> = Api::namespaced(client.clone(), ns);
                let list = api.list(&ListParams::default()).await?;
                all.extend(list.items);
            }
            Ok(all)
        }
    }
}

pub async fn list_services(client: Client, scope: &NamespaceScope) -> Result<Vec<Service>> {
    match scope {
        NamespaceScope::ClusterWide => {
            let api: Api<Service> = Api::all(client);
            let list = api.list(&ListParams::default().limit(500)).await?;
            Ok(list
                .items
                .into_iter()
                .filter(|svc| {
                    svc.metadata
                        .namespace
                        .as_deref()
                        .map(|ns| crate::namespace_scope::include_namespace(ns, scope))
                        .unwrap_or(true)
                })
                .collect())
        }
        NamespaceScope::Namespaces(namespaces) => {
            let mut all = Vec::new();
            for ns in namespaces {
                let api: Api<Service> = Api::namespaced(client.clone(), ns);
                let list = api.list(&ListParams::default().limit(500)).await?;
                all.extend(list.items);
            }
            Ok(all)
        }
    }
}
