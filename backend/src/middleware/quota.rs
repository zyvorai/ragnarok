// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Request, State},
    http::Method,
    middleware::Next,
    response::Response,
};

use crate::confidential::models::{ConfidentialTee, ConfidentialVmSpec};
use crate::error::AppError;
use crate::models::CreateVmRequest;
use crate::namespace_scope::NamespaceScope;
use crate::AppState;

/// Middleware that checks resource quotas before VM creation.
/// Applied only to POST /vms (VM creation endpoint).
pub async fn check_quota(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let is_vm_create = req.method() == Method::POST && req.uri().path().ends_with("/vms");

    if !is_vm_create {
        return Ok(next.run(req).await);
    }

    let namespace = &state.config.default_namespace;

    if let Some(quota) = fetch_namespace_quota(&state.db, namespace).await? {
        if let Some(max_vms) = quota.max_vms {
            let scope = NamespaceScope::Namespaces(vec![namespace.clone()]);
            let current_vms = state
                .vm_service
                .list_vms_with_scope(None, scope)
                .await
                .map(|vms| vms.len() as i64)
                .unwrap_or(0);

            if current_vms >= max_vms {
                return Err(AppError::Forbidden(format!(
                    "Quota exceeded: namespace '{}' is limited to {} VMs ({} currently running)",
                    namespace, max_vms, current_vms
                )));
            }
        }
    }

    Ok(next.run(req).await)
}

/// Enforce confidential quota columns after the create payload is parsed (target namespace known).
pub async fn enforce_confidential_quotas(
    state: &AppState,
    cluster_id: Option<&str>,
    namespace: &str,
    req: &CreateVmRequest,
) -> Result<(), AppError> {
    let Some(quota) = fetch_namespace_quota(&state.db, namespace).await? else {
        return Ok(());
    };

    let scope = NamespaceScope::Namespaces(vec![namespace.to_string()]);
    let vms = state
        .vm_service
        .list_vms_with_scope(cluster_id, scope)
        .await
        .unwrap_or_default();

    let conf = req.confidential.as_ref();
    let is_confidential = conf.map(|c| c.enabled).unwrap_or(false);
    let is_snp = is_confidential
        && conf
            .map(|c| {
                matches!(
                    c.tee,
                    ConfidentialTee::SevSnp | ConfidentialTee::Sev | ConfidentialTee::SevEs
                )
            })
            .unwrap_or(false);
    let is_gpu_pool = req
        .runtime_pool_ref
        .as_deref()
        .map(|p| p.contains("gpu"))
        .unwrap_or(false)
        || req
            .labels
            .as_ref()
            .and_then(|l| l.get("ragnarok.zyvor.dev/workload"))
            .and_then(|v| v.as_str())
            .map(|w| w == "ai" || w.contains("gpu"))
            .unwrap_or(false);

    if let Some(max_snp) = quota.max_snp_vms {
        if is_snp {
            let current = vms
                .iter()
                .filter(|vm| vm_is_snp(vm.confidential.as_ref()))
                .count() as i64;
            if current >= max_snp {
                return Err(AppError::Forbidden(format!(
                    "Quota exceeded: namespace '{}' allows at most {} SEV-SNP confidential VMs ({} exist)",
                    namespace, max_snp, current
                )));
            }
        }
    }

    if let Some(max_vcpu) = quota.max_confidential_vcpu {
        if is_confidential {
            let current_vcpu: i64 = vms
                .iter()
                .filter(|vm| vm.confidential.as_ref().map(|c| c.enabled).unwrap_or(false))
                .map(|vm| vm.cpu as i64)
                .sum();
            let requested = req.cpu as i64;
            if current_vcpu + requested > max_vcpu {
                return Err(AppError::Forbidden(format!(
                    "Quota exceeded: namespace '{}' confidential vCPU limit is {} ({} in use, {} requested)",
                    namespace, max_vcpu, current_vcpu, requested
                )));
            }
        }
    }

    if let Some(max_gpu) = quota.max_gpu_confidential_pods {
        if is_gpu_pool && is_confidential {
            let current = count_gpu_confidential_workloads(state, cluster_id, namespace).await;
            if current >= max_gpu {
                return Err(AppError::Forbidden(format!(
                    "Quota exceeded: namespace '{}' allows at most {} GPU confidential workloads ({} exist)",
                    namespace, max_gpu, current
                )));
            }
        }
    }

    Ok(())
}

async fn count_gpu_confidential_workloads(
    state: &AppState,
    cluster_id: Option<&str>,
    namespace: &str,
) -> i64 {
    let Some(client) = state.cluster_manager.get_client(cluster_id).await.ok() else {
        return 0;
    };
    use kube::api::{Api, ListParams};
    let api: Api<crate::kube::virt::VirtualMachine> = Api::namespaced(client, namespace);
    let Ok(list) = api.list(&ListParams::default()).await else {
        return 0;
    };
    list.items
        .iter()
        .filter(|vm| {
            let labels = vm.metadata.labels.as_ref();
            let pool = labels
                .and_then(|l| l.get("ragnarok.zyvor.dev/runtime-pool"))
                .map(|s| s.contains("gpu"))
                .unwrap_or(false);
            let confidential = labels
                .and_then(|l| l.get("ragnarok.zyvor.dev/confidential"))
                .map(|s| s == "true")
                .unwrap_or(false);
            pool && confidential
        })
        .count() as i64
}

fn vm_is_snp(conf: Option<&ConfidentialVmSpec>) -> bool {
    conf.map(|c| {
        c.enabled
            && matches!(
                c.tee,
                ConfidentialTee::SevSnp | ConfidentialTee::Sev | ConfidentialTee::SevEs
            )
    })
    .unwrap_or(false)
}

#[derive(sqlx::FromRow)]
pub struct QuotaRow {
    pub max_vms: Option<i64>,
    pub max_cpu_cores: Option<i64>,
    pub max_memory_gb: Option<i64>,
    pub max_snp_vms: Option<i64>,
    pub max_confidential_vcpu: Option<i64>,
    pub max_gpu_confidential_pods: Option<i64>,
}

pub async fn fetch_namespace_quota(
    db: &crate::db::DbPool,
    namespace: &str,
) -> Result<Option<QuotaRow>, AppError> {
    sqlx::query_as::<_, QuotaRow>(
        "SELECT max_vms, max_cpu_cores, max_memory_gb, max_snp_vms, max_confidential_vcpu, max_gpu_confidential_pods
         FROM resource_quotas WHERE scope_type = 'namespace' AND scope_value = ?",
    )
    .bind(namespace)
    .fetch_optional(db)
    .await
    .map_err(AppError::DatabaseError)
}
