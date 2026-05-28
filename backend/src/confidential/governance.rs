// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Trust domains, confidential audit, and extended quotas.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use crate::db::DbPool;
use crate::error::{AppError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrustDomain {
    pub id: String,
    pub name: String,
    pub description: String,
    pub allowed_pools: Vec<String>,
    pub namespace_bindings: Vec<String>,
    pub spiffe_trust_domain: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTrustDomainRequest {
    pub name: String,
    pub description: Option<String>,
    pub allowed_pools: Vec<String>,
    pub namespace_bindings: Vec<String>,
    pub spiffe_trust_domain: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfidentialAuditEvent {
    pub id: String,
    pub event_type: String,
    pub actor: String,
    pub resource_type: String,
    pub resource_id: String,
    pub detail: String,
    pub created_at: String,
}

pub async fn list_trust_domains(db: &DbPool) -> Result<Vec<TrustDomain>> {
    let rows = sqlx::query_as::<_, TrustDomainRow>(
        "SELECT id, name, description, allowed_pools, namespace_bindings, spiffe_trust_domain, created_at
         FROM trust_domains ORDER BY name",
    )
    .fetch_all(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn create_trust_domain(
    db: &DbPool,
    req: CreateTrustDomainRequest,
) -> Result<TrustDomain> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let pools = serde_json::to_string(&req.allowed_pools).unwrap_or_else(|_| "[]".into());
    let ns = serde_json::to_string(&req.namespace_bindings).unwrap_or_else(|_| "[]".into());
    sqlx::query(
        "INSERT INTO trust_domains (id, name, description, allowed_pools, namespace_bindings, spiffe_trust_domain, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&req.name)
    .bind(req.description.as_deref().unwrap_or(""))
    .bind(&pools)
    .bind(&ns)
    .bind(&req.spiffe_trust_domain)
    .bind(&now)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(TrustDomain {
        id,
        name: req.name,
        description: req.description.unwrap_or_default(),
        allowed_pools: req.allowed_pools,
        namespace_bindings: req.namespace_bindings,
        spiffe_trust_domain: req.spiffe_trust_domain,
        created_at: now,
    })
}

pub async fn delete_trust_domain(db: &DbPool, id: &str) -> Result<()> {
    let r = sqlx::query("DELETE FROM trust_domains WHERE id = ?")
        .bind(id)
        .execute(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    if r.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Trust domain '{id}' not found")));
    }
    Ok(())
}

pub async fn append_audit(
    db: &DbPool,
    event_type: &str,
    actor: &str,
    resource_type: &str,
    resource_id: &str,
    detail: &str,
) -> Result<()> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO confidential_audit_log (id, event_type, actor, resource_type, resource_id, detail, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(event_type)
    .bind(actor)
    .bind(resource_type)
    .bind(resource_id)
    .bind(detail)
    .bind(&now)
    .execute(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(())
}

pub async fn list_audit(db: &DbPool, limit: i64) -> Result<Vec<ConfidentialAuditEvent>> {
    let rows = sqlx::query_as::<_, AuditRow>(
        "SELECT id, event_type, actor, resource_type, resource_id, detail, created_at
         FROM confidential_audit_log ORDER BY created_at DESC LIMIT ?",
    )
    .bind(limit)
    .fetch_all(db)
    .await
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn count_audit(db: &DbPool) -> Result<i64> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM confidential_audit_log")
        .fetch_one(db)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(row.0)
}

pub fn trust_domain_allows_pool(domain: &TrustDomain, pool_name: &str) -> bool {
    domain.allowed_pools.is_empty() || domain.allowed_pools.iter().any(|p| p == pool_name)
}

/// Returns Err when a namespace-bound trust domain rejects the runtime pool (Phase 6).
pub fn validate_pool_for_namespace(
    domains: &[TrustDomain],
    namespace: &str,
    pool_name: &str,
) -> std::result::Result<(), String> {
    for d in domains {
        if d.namespace_bindings.iter().any(|n| n == namespace)
            && !trust_domain_allows_pool(d, pool_name)
        {
            return Err(format!(
                "Trust domain '{}' does not allow runtime pool '{}'",
                d.name, pool_name
            ));
        }
    }
    Ok(())
}

#[derive(sqlx::FromRow)]
struct TrustDomainRow {
    id: String,
    name: String,
    description: String,
    allowed_pools: String,
    namespace_bindings: String,
    spiffe_trust_domain: Option<String>,
    created_at: String,
}

impl From<TrustDomainRow> for TrustDomain {
    fn from(r: TrustDomainRow) -> Self {
        Self {
            id: r.id,
            name: r.name,
            description: r.description,
            allowed_pools: serde_json::from_str(&r.allowed_pools).unwrap_or_default(),
            namespace_bindings: serde_json::from_str(&r.namespace_bindings).unwrap_or_default(),
            spiffe_trust_domain: r.spiffe_trust_domain,
            created_at: r.created_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct AuditRow {
    id: String,
    event_type: String,
    actor: String,
    resource_type: String,
    resource_id: String,
    detail: String,
    created_at: String,
}

impl From<AuditRow> for ConfidentialAuditEvent {
    fn from(r: AuditRow) -> Self {
        Self {
            id: r.id,
            event_type: r.event_type,
            actor: r.actor,
            resource_type: r.resource_type,
            resource_id: r.resource_id,
            detail: r.detail,
            created_at: r.created_at,
        }
    }
}
