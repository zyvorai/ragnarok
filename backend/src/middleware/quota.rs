use axum::{
    extract::{Request, State},
    http::Method,
    middleware::Next,
    response::Response,
};

use crate::error::AppError;
use crate::AppState;

/// Middleware that checks resource quotas before VM creation.
/// Applied only to POST /vms (VM creation endpoint).
pub async fn check_quota(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    // Only check quotas on VM creation
    let is_vm_create = req.method() == Method::POST && req.uri().path().ends_with("/vms");

    if !is_vm_create {
        return Ok(next.run(req).await);
    }

    let namespace = &state.config.default_namespace;

    // Check namespace-scoped quota
    let quota = sqlx::query_as::<_, QuotaRow>(
        "SELECT max_vms, max_cpu_cores, max_memory_gb FROM resource_quotas WHERE scope_type = 'namespace' AND scope_value = ?"
    )
    .bind(namespace)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten();

    if let Some(quota) = quota {
        // Count current VMs
        if let Some(max_vms) = quota.max_vms {
            let scope = crate::namespace_scope::NamespaceScope::Namespaces(vec![namespace.clone()]);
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

#[derive(sqlx::FromRow)]
#[allow(dead_code)]
struct QuotaRow {
    max_vms: Option<i64>,
    max_cpu_cores: Option<i64>,
    max_memory_gb: Option<i64>,
}
