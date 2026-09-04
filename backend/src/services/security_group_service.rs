// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Named, reusable security groups (OpenStack-style) attachable to multiple VMs, and their
//! per-VM attachment/detachment. DB rows are the source of truth; the generated
//! `NetworkPolicy`/`CiliumNetworkPolicy` per VM is a derived artifact rebuilt from these rows
//! on every attach/detach/edit -- see `kube::security_group_policy` for that materialization
//! and `routes::security_groups` for the HTTP surface.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::db::DbPool;
use crate::error::{AppError, Result};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Ingress,
    Egress,
}

impl Direction {
    fn as_str(&self) -> &'static str {
        match self {
            Direction::Ingress => "ingress",
            Direction::Egress => "egress",
        }
    }

    fn parse(s: &str) -> Self {
        match s {
            "egress" => Direction::Egress,
            _ => Direction::Ingress,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Tcp,
    Udp,
    Icmp,
    All,
}

impl Protocol {
    fn as_str(&self) -> &'static str {
        match self {
            Protocol::Tcp => "tcp",
            Protocol::Udp => "udp",
            Protocol::Icmp => "icmp",
            Protocol::All => "all",
        }
    }

    fn parse(s: &str) -> Self {
        match s {
            "udp" => Protocol::Udp,
            "icmp" => Protocol::Icmp,
            "all" => Protocol::All,
            _ => Protocol::Tcp,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityGroupRule {
    pub id: String,
    pub direction: Direction,
    pub protocol: Protocol,
    pub port_min: Option<u16>,
    pub port_max: Option<u16>,
    pub cidr: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityGroup {
    pub id: String,
    pub name: String,
    pub namespace: String,
    pub description: String,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub rules: Vec<SecurityGroupRule>,
}

#[derive(Debug, Deserialize)]
pub struct CreateRuleRequest {
    pub direction: Direction,
    pub protocol: Protocol,
    #[serde(default)]
    pub port_min: Option<u16>,
    #[serde(default)]
    pub port_max: Option<u16>,
    #[serde(default)]
    pub cidr: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSecurityGroupRequest {
    pub name: String,
    pub namespace: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub rules: Vec<CreateRuleRequest>,
}

/// Minimal IPv4/IPv6 CIDR check (no external crate): address parses, and an optional
/// `/prefix` is a plausible bit length for that address family.
fn validate_cidr(cidr: &str) -> Result<()> {
    let (addr_part, prefix_part) = match cidr.split_once('/') {
        Some((a, p)) => (a, Some(p)),
        None => (cidr, None),
    };
    let addr: std::net::IpAddr = addr_part
        .parse()
        .map_err(|_| AppError::ValidationError(format!("Invalid CIDR '{cidr}': bad address")))?;
    if let Some(p) = prefix_part {
        let max_bits = if addr.is_ipv4() { 32 } else { 128 };
        let bits: u8 = p
            .parse()
            .map_err(|_| AppError::ValidationError(format!("Invalid CIDR '{cidr}': bad prefix")))?;
        if bits > max_bits {
            return Err(AppError::ValidationError(format!(
                "Invalid CIDR '{cidr}': prefix must be 0-{max_bits}"
            )));
        }
    }
    Ok(())
}

fn validate_rule(r: &CreateRuleRequest) -> Result<()> {
    if let (Some(min), Some(max)) = (r.port_min, r.port_max) {
        if min > max {
            return Err(AppError::ValidationError(
                "port_min must be <= port_max".to_string(),
            ));
        }
    }
    if let Some(cidr) = &r.cidr {
        validate_cidr(cidr)?;
    }
    Ok(())
}

pub struct SecurityGroupService {
    db: DbPool,
}

impl SecurityGroupService {
    pub fn new(db: DbPool) -> Self {
        Self { db }
    }

    async fn load_rules(&self, group_id: &str) -> Result<Vec<SecurityGroupRule>> {
        let rows = sqlx::query_as::<_, SecurityGroupRuleRow>(
            "SELECT id, direction, protocol, port_min, port_max, cidr, description
             FROM security_group_rules WHERE security_group_id = ? ORDER BY id",
        )
        .bind(group_id)
        .fetch_all(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to list security group rules: {e}")))?;
        Ok(rows.into_iter().map(Into::into).collect())
    }

    pub async fn list(&self, namespace: Option<&str>) -> Result<Vec<SecurityGroup>> {
        let rows = if let Some(ns) = namespace {
            sqlx::query_as::<_, SecurityGroupRow>(
                "SELECT id, name, namespace, description, created_by, created_at, updated_at
                 FROM security_groups WHERE namespace = ? ORDER BY name",
            )
            .bind(ns)
            .fetch_all(&self.db)
            .await
        } else {
            sqlx::query_as::<_, SecurityGroupRow>(
                "SELECT id, name, namespace, description, created_by, created_at, updated_at
                 FROM security_groups ORDER BY namespace, name",
            )
            .fetch_all(&self.db)
            .await
        }
        .map_err(|e| AppError::Internal(format!("Failed to list security groups: {e}")))?;

        let mut out = Vec::with_capacity(rows.len());
        for row in rows {
            let rules = self.load_rules(&row.id).await?;
            out.push(row.into_group(rules));
        }
        Ok(out)
    }

    pub async fn get(&self, id: &str) -> Result<SecurityGroup> {
        let row = sqlx::query_as::<_, SecurityGroupRow>(
            "SELECT id, name, namespace, description, created_by, created_at, updated_at
             FROM security_groups WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to load security group: {e}")))?
        .ok_or_else(|| AppError::NotFound(format!("Security group '{id}' not found")))?;
        let rules = self.load_rules(&row.id).await?;
        Ok(row.into_group(rules))
    }

    pub async fn create(
        &self,
        req: CreateSecurityGroupRequest,
        created_by: &str,
    ) -> Result<SecurityGroup> {
        if req.name.trim().is_empty() {
            return Err(AppError::ValidationError(
                "Security group name is required".to_string(),
            ));
        }
        for r in &req.rules {
            validate_rule(r)?;
        }

        let id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();

        sqlx::query(
            "INSERT INTO security_groups (id, name, namespace, description, created_by, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(req.name.trim())
        .bind(&req.namespace)
        .bind(req.description.clone().unwrap_or_default())
        .bind(created_by)
        .bind(&now)
        .bind(&now)
        .execute(&self.db)
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("UNIQUE") {
                AppError::Conflict(format!(
                    "Security group '{}' already exists in namespace '{}'",
                    req.name, req.namespace
                ))
            } else {
                AppError::Internal(format!("Failed to create security group: {e}"))
            }
        })?;

        for r in &req.rules {
            self.insert_rule(&id, r).await?;
        }

        self.get(&id).await
    }

    async fn insert_rule(&self, group_id: &str, r: &CreateRuleRequest) -> Result<String> {
        let rule_id = uuid::Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO security_group_rules (id, security_group_id, direction, protocol, port_min, port_max, cidr, description)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&rule_id)
        .bind(group_id)
        .bind(r.direction.as_str())
        .bind(r.protocol.as_str())
        .bind(r.port_min.map(|p| p as i32))
        .bind(r.port_max.map(|p| p as i32))
        .bind(r.cidr.clone().unwrap_or_else(|| "0.0.0.0/0".to_string()))
        .bind(r.description.clone().unwrap_or_default())
        .execute(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to add security group rule: {e}")))?;
        Ok(rule_id)
    }

    /// Full rule-list replace: deletes all existing rules for the group and inserts `req.rules`
    /// -- simplest, unambiguous semantics for an editor UI that submits the whole rule list.
    pub async fn replace(&self, id: &str, req: CreateSecurityGroupRequest) -> Result<SecurityGroup> {
        // Ensures the group exists before mutating.
        self.get(id).await?;
        if req.name.trim().is_empty() {
            return Err(AppError::ValidationError(
                "Security group name is required".to_string(),
            ));
        }
        for r in &req.rules {
            validate_rule(r)?;
        }

        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "UPDATE security_groups SET name = ?, description = ?, updated_at = ? WHERE id = ?",
        )
        .bind(req.name.trim())
        .bind(req.description.clone().unwrap_or_default())
        .bind(&now)
        .bind(id)
        .execute(&self.db)
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("UNIQUE") {
                AppError::Conflict(format!(
                    "Security group '{}' already exists in namespace '{}'",
                    req.name, req.namespace
                ))
            } else {
                AppError::Internal(format!("Failed to update security group: {e}"))
            }
        })?;

        sqlx::query("DELETE FROM security_group_rules WHERE security_group_id = ?")
            .bind(id)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to clear security group rules: {e}")))?;

        for r in &req.rules {
            self.insert_rule(id, r).await?;
        }

        self.get(id).await
    }

    pub async fn add_rule(&self, group_id: &str, req: CreateRuleRequest) -> Result<SecurityGroupRule> {
        self.get(group_id).await?;
        validate_rule(&req)?;
        let rule_id = self.insert_rule(group_id, &req).await?;
        sqlx::query("UPDATE security_groups SET updated_at = ? WHERE id = ?")
            .bind(Utc::now().to_rfc3339())
            .bind(group_id)
            .execute(&self.db)
            .await
            .ok();
        self.load_rules(group_id)
            .await?
            .into_iter()
            .find(|r| r.id == rule_id)
            .ok_or_else(|| AppError::Internal("Rule vanished immediately after insert".to_string()))
    }

    pub async fn delete_rule(&self, group_id: &str, rule_id: &str) -> Result<()> {
        let result = sqlx::query(
            "DELETE FROM security_group_rules WHERE id = ? AND security_group_id = ?",
        )
        .bind(rule_id)
        .bind(group_id)
        .execute(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to delete rule: {e}")))?;
        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!(
                "Rule '{rule_id}' not found in security group '{group_id}'"
            )));
        }
        sqlx::query("UPDATE security_groups SET updated_at = ? WHERE id = ?")
            .bind(Utc::now().to_rfc3339())
            .bind(group_id)
            .execute(&self.db)
            .await
            .ok();
        Ok(())
    }

    /// Deletes a security group. Refuses if it's still attached to any VM unless `force`,
    /// since `ON DELETE CASCADE` on `vm_security_groups` would otherwise silently strip
    /// enforcement from live VMs.
    pub async fn delete(&self, id: &str, force: bool) -> Result<()> {
        self.get(id).await?;
        if !force {
            let attached: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM vm_security_groups WHERE security_group_id = ?",
            )
            .bind(id)
            .fetch_one(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to check attachments: {e}")))?;
            if attached > 0 {
                return Err(AppError::Conflict(format!(
                    "Security group '{id}' is attached to {attached} VM(s); detach first or pass force=true"
                )));
            }
        }
        sqlx::query("DELETE FROM security_groups WHERE id = ?")
            .bind(id)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to delete security group: {e}")))?;
        Ok(())
    }

    pub async fn list_for_vm(&self, vm_namespace: &str, vm_name: &str) -> Result<Vec<SecurityGroup>> {
        let ids: Vec<String> = sqlx::query_scalar(
            "SELECT security_group_id FROM vm_security_groups WHERE vm_namespace = ? AND vm_name = ?",
        )
        .bind(vm_namespace)
        .bind(vm_name)
        .fetch_all(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to list VM security groups: {e}")))?;

        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            // A group can be deleted out from under a VM's attachment row only via `force`
            // detach semantics we don't currently expose; tolerate a miss defensively anyway.
            if let Ok(g) = self.get(&id).await {
                out.push(g);
            }
        }
        Ok(out)
    }

    pub async fn attach_to_vm(&self, vm_namespace: &str, vm_name: &str, sg_id: &str) -> Result<()> {
        let group = self.get(sg_id).await?;
        if group.namespace != vm_namespace {
            return Err(AppError::ValidationError(format!(
                "Security group '{sg_id}' belongs to namespace '{}', not '{vm_namespace}'",
                group.namespace
            )));
        }
        sqlx::query(
            "INSERT INTO vm_security_groups (vm_namespace, vm_name, security_group_id, attached_at)
             VALUES (?, ?, ?, ?)",
        )
        .bind(vm_namespace)
        .bind(vm_name)
        .bind(sg_id)
        .bind(Utc::now().to_rfc3339())
        .execute(&self.db)
        .await
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("UNIQUE") || msg.contains("PRIMARY KEY") {
                AppError::Conflict(format!(
                    "Security group '{sg_id}' is already attached to {vm_namespace}/{vm_name}"
                ))
            } else {
                AppError::Internal(format!("Failed to attach security group: {e}"))
            }
        })?;
        Ok(())
    }

    pub async fn detach_from_vm(&self, vm_namespace: &str, vm_name: &str, sg_id: &str) -> Result<()> {
        let result = sqlx::query(
            "DELETE FROM vm_security_groups WHERE vm_namespace = ? AND vm_name = ? AND security_group_id = ?",
        )
        .bind(vm_namespace)
        .bind(vm_name)
        .bind(sg_id)
        .execute(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to detach security group: {e}")))?;
        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!(
                "Security group '{sg_id}' is not attached to {vm_namespace}/{vm_name}"
            )));
        }
        Ok(())
    }

    /// Removes all `vm_security_groups` rows for a VM -- called from `vm_service::delete_vm`
    /// since these DB rows aren't tied to any Kubernetes owner-reference GC.
    pub async fn delete_vm_associations(&self, vm_namespace: &str, vm_name: &str) -> Result<()> {
        sqlx::query("DELETE FROM vm_security_groups WHERE vm_namespace = ? AND vm_name = ?")
            .bind(vm_namespace)
            .bind(vm_name)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to clean up VM security groups: {e}")))?;
        Ok(())
    }
}

#[derive(sqlx::FromRow)]
struct SecurityGroupRow {
    id: String,
    name: String,
    namespace: String,
    description: String,
    created_by: String,
    created_at: String,
    updated_at: String,
}

impl SecurityGroupRow {
    fn into_group(self, rules: Vec<SecurityGroupRule>) -> SecurityGroup {
        SecurityGroup {
            id: self.id,
            name: self.name,
            namespace: self.namespace,
            description: self.description,
            created_by: self.created_by,
            created_at: chrono::DateTime::parse_from_rfc3339(&self.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            updated_at: chrono::DateTime::parse_from_rfc3339(&self.updated_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            rules,
        }
    }
}

#[derive(sqlx::FromRow)]
struct SecurityGroupRuleRow {
    id: String,
    direction: String,
    protocol: String,
    port_min: Option<i32>,
    port_max: Option<i32>,
    cidr: String,
    description: String,
}

impl From<SecurityGroupRuleRow> for SecurityGroupRule {
    fn from(r: SecurityGroupRuleRow) -> Self {
        Self {
            id: r.id,
            direction: Direction::parse(&r.direction),
            protocol: Protocol::parse(&r.protocol),
            port_min: r.port_min.map(|p| p as u16),
            port_max: r.port_max.map(|p| p as u16),
            cidr: r.cidr,
            description: r.description,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_cidr_accepts_v4_and_v6() {
        assert!(validate_cidr("10.0.0.0/8").is_ok());
        assert!(validate_cidr("203.0.113.5").is_ok());
        assert!(validate_cidr("::/0").is_ok());
        assert!(validate_cidr("2001:db8::/32").is_ok());
    }

    #[test]
    fn validate_cidr_rejects_bad_input() {
        assert!(validate_cidr("not-an-ip/8").is_err());
        assert!(validate_cidr("10.0.0.0/99").is_err());
        assert!(validate_cidr("10.0.0.0/abc").is_err());
    }

    #[test]
    fn validate_rule_rejects_inverted_port_range() {
        let r = CreateRuleRequest {
            direction: Direction::Ingress,
            protocol: Protocol::Tcp,
            port_min: Some(100),
            port_max: Some(50),
            cidr: None,
            description: None,
        };
        assert!(validate_rule(&r).is_err());
    }

    #[test]
    fn validate_rule_accepts_well_formed() {
        let r = CreateRuleRequest {
            direction: Direction::Ingress,
            protocol: Protocol::Tcp,
            port_min: Some(22),
            port_max: Some(22),
            cidr: Some("0.0.0.0/0".to_string()),
            description: None,
        };
        assert!(validate_rule(&r).is_ok());
    }
}
