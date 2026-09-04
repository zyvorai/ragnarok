// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use crate::db::DbPool;
use crate::error::{AppError, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmTemplate {
    pub id: String,
    pub name: String,
    pub description: String,
    pub cpu: u32,
    pub memory: String,
    pub disk: String,
    pub image: String,
    pub source_type: String,
    pub network: Option<String>,
    pub auto_start: bool,
    pub ssh_keys: Vec<String>,
    pub labels: serde_json::Value,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTemplateRequest {
    pub name: String,
    pub description: Option<String>,
    pub cpu: u32,
    pub memory: String,
    pub disk: String,
    pub image: String,
    pub source_type: Option<String>,
    pub network: Option<String>,
    pub auto_start: Option<bool>,
    pub ssh_keys: Option<Vec<String>>,
    pub labels: Option<serde_json::Value>,
}

pub struct TemplateService {
    db: DbPool,
}

impl TemplateService {
    pub fn new(db: DbPool) -> Self {
        Self { db }
    }

    pub async fn list(&self) -> Result<Vec<VmTemplate>> {
        let rows = sqlx::query_as::<_, TemplateRow>(
            "SELECT id, name, description, cpu, memory, disk, image, source_type, network, auto_start, ssh_keys, labels, created_by, created_at, updated_at FROM vm_templates ORDER BY name"
        )
        .fetch_all(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Failed to list templates: {}", e)))?;

        Ok(rows.into_iter().map(|r| r.into()).collect())
    }

    pub async fn get(&self, id: &str) -> Result<VmTemplate> {
        let row = sqlx::query_as::<_, TemplateRow>(
            "SELECT id, name, description, cpu, memory, disk, image, source_type, network, auto_start, ssh_keys, labels, created_by, created_at, updated_at FROM vm_templates WHERE id = ?"
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppError::Internal(format!("Database error: {}", e)))?;

        match row {
            Some(r) => Ok(r.into()),
            None => Err(AppError::NotFound(format!("Template '{}' not found", id))),
        }
    }

    pub async fn create(&self, req: CreateTemplateRequest, created_by: &str) -> Result<VmTemplate> {
        let id = req.name.to_lowercase().replace(' ', "-");
        let now = Utc::now();
        let now_str = now.to_rfc3339();
        let source_type = req
            .source_type
            .unwrap_or_else(|| "container_disk".to_string());
        let auto_start = req.auto_start.unwrap_or(true);
        let ssh_keys_str = serde_json::to_string(&req.ssh_keys.clone().unwrap_or_default())
            .unwrap_or_else(|_| "[]".to_string());
        let labels_str =
            serde_json::to_string(&req.labels.clone().unwrap_or(serde_json::json!({})))
                .unwrap_or_else(|_| "{}".to_string());

        let result = sqlx::query(
            "INSERT INTO vm_templates (id, name, description, cpu, memory, disk, image, source_type, network, auto_start, ssh_keys, labels, created_by, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&id)
        .bind(&req.name)
        .bind(req.description.as_deref().unwrap_or(""))
        .bind(req.cpu as i64)
        .bind(&req.memory)
        .bind(&req.disk)
        .bind(&req.image)
        .bind(&source_type)
        .bind(&req.network)
        .bind(auto_start as i32)
        .bind(&ssh_keys_str)
        .bind(&labels_str)
        .bind(created_by)
        .bind(&now_str)
        .bind(&now_str)
        .execute(&self.db)
        .await;

        match result {
            Ok(_) => Ok(VmTemplate {
                id,
                name: req.name,
                description: req.description.unwrap_or_default(),
                cpu: req.cpu,
                memory: req.memory,
                disk: req.disk,
                image: req.image,
                source_type,
                network: req.network,
                auto_start,
                ssh_keys: req.ssh_keys.unwrap_or_default(),
                labels: req.labels.unwrap_or(serde_json::json!({})),
                created_by: created_by.to_string(),
                created_at: now,
                updated_at: now,
            }),
            Err(e) => {
                let msg = e.to_string();
                if msg.contains("UNIQUE") {
                    Err(AppError::Conflict(format!(
                        "Template '{}' already exists",
                        req.name
                    )))
                } else {
                    Err(AppError::Internal(format!(
                        "Failed to create template: {}",
                        e
                    )))
                }
            }
        }
    }

    pub async fn delete(&self, id: &str) -> Result<()> {
        let result = sqlx::query("DELETE FROM vm_templates WHERE id = ?")
            .bind(id)
            .execute(&self.db)
            .await
            .map_err(|e| AppError::Internal(format!("Database error: {}", e)))?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Template '{}' not found", id)));
        }
        Ok(())
    }
}

#[derive(sqlx::FromRow)]
struct TemplateRow {
    id: String,
    name: String,
    description: String,
    cpu: i64,
    memory: String,
    disk: String,
    image: String,
    source_type: String,
    network: Option<String>,
    auto_start: i32,
    ssh_keys: String,
    labels: String,
    created_by: String,
    created_at: String,
    updated_at: String,
}

/// Applies a persisted [`VmTemplate`] onto [`crate::models::CreateVmRequest`] (same semantics as
/// `POST /vms` with `template_id`). Clears `template_id` on the result.
pub fn merge_create_vm_with_template(
    mut req: crate::models::CreateVmRequest,
    t: &VmTemplate,
) -> crate::models::CreateVmRequest {
    req.cpu = t.cpu;
    req.memory = t.memory.clone();
    req.disk = t.disk.clone();
    req.image = t.image.clone();
    req.network = t.network.clone().or(req.network.clone());
    req.auto_start = Some(t.auto_start);
    let st = if t.source_type.is_empty() {
        "container_disk".to_string()
    } else {
        t.source_type.clone()
    };
    req.source_type = Some(st);

    let mut keys: Vec<String> = t.ssh_keys.clone();
    if let Some(ref rk) = req.ssh_keys {
        keys.extend(rk.iter().cloned());
    }
    keys.sort();
    keys.dedup();
    req.ssh_keys = if keys.is_empty() { None } else { Some(keys) };

    let mut merged = serde_json::json!({});
    if let Some(obj) = t.labels.as_object() {
        for (k, v) in obj {
            merged[k] = v.clone();
        }
    }
    if let Some(obj) = req.labels.as_ref().and_then(|x| x.as_object()) {
        for (k, v) in obj {
            merged[k] = v.clone();
        }
    }
    req.labels = if merged.as_object().map(|o| o.is_empty()).unwrap_or(true) {
        None
    } else {
        Some(merged)
    };

    if req.confidential.is_none() {
        if let Some(conf) = confidential_from_template_labels(&t.labels) {
            req.confidential = Some(conf);
        }
    }

    req.template_id = None;
    req
}

fn confidential_from_template_labels(
    labels: &serde_json::Value,
) -> Option<crate::confidential::ConfidentialVmSpec> {
    let obj = labels.as_object()?;
    if let Some(raw) = obj.get("ragnarok.zyvor.dev/confidential-spec") {
        if let Some(s) = raw.as_str() {
            if let Ok(c) = serde_json::from_str::<crate::confidential::ConfidentialVmSpec>(s) {
                if c.enabled {
                    return Some(c);
                }
            }
        }
    }
    let profile = obj.get("ragnarok.zyvor.dev/template-profile")?.as_str()?;
    if !profile.starts_with("confidential") {
        return None;
    }
    use crate::confidential::models::{
        AttestationPolicy, ConfidentialAttestationSpec, ConfidentialIsolationSpec, ConfidentialTee,
        ConfidentialVmSpec,
    };
    let tee = match obj
        .get("ragnarok.zyvor.dev/tee")
        .and_then(|v| v.as_str())
        .unwrap_or("sev-snp")
    {
        "tdx" => ConfidentialTee::Tdx,
        "sev-es" => ConfidentialTee::SevEs,
        "sev" => ConfidentialTee::Sev,
        _ => ConfidentialTee::SevSnp,
    };
    Some(ConfidentialVmSpec {
        enabled: true,
        tee,
        attestation: ConfidentialAttestationSpec {
            required: true,
            policy: AttestationPolicy::Strict,
        },
        isolation: ConfidentialIsolationSpec {
            vtpm: true,
            encrypted_state: true,
            debug_allowed: false,
        },
        ..Default::default()
    })
}

impl From<TemplateRow> for VmTemplate {
    fn from(r: TemplateRow) -> Self {
        Self {
            id: r.id,
            name: r.name,
            description: r.description,
            cpu: r.cpu as u32,
            memory: r.memory,
            disk: r.disk,
            image: r.image,
            source_type: r.source_type,
            network: r.network,
            auto_start: r.auto_start != 0,
            ssh_keys: serde_json::from_str(&r.ssh_keys).unwrap_or_default(),
            labels: serde_json::from_str(&r.labels).unwrap_or(serde_json::json!({})),
            created_by: r.created_by,
            created_at: chrono::DateTime::parse_from_rfc3339(&r.created_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            updated_at: chrono::DateTime::parse_from_rfc3339(&r.updated_at)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}

#[cfg(test)]
mod merge_tests {
    use super::{merge_create_vm_with_template, VmTemplate};
    use crate::models::CreateVmRequest;
    use chrono::Utc;
    use serde_json::json;

    fn base_template() -> VmTemplate {
        VmTemplate {
            id: "tpl-1".into(),
            name: "Small".into(),
            description: "".into(),
            cpu: 4,
            memory: "8Gi".into(),
            disk: "40Gi".into(),
            image: "quay.io/img:latest".into(),
            source_type: "container_disk".into(),
            network: Some("blue".into()),
            auto_start: false,
            ssh_keys: vec!["ssh-rsa AAA".into(), "ssh-ed25519 BBB".into()],
            labels: json!({ "team": "a", "tier": "gold" }),
            created_by: "test".into(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    fn base_request() -> CreateVmRequest {
        CreateVmRequest {
            name: "vm1".into(),
            namespace: Some("ns1".into()),
            cpu: 1,
            memory: "1Gi".into(),
            disk: "10Gi".into(),
            image: "old".into(),
            network: Some("default".into()),
            auto_start: Some(true),
            source_type: None,
            pvc_name: None,
            datavolume_name: None,
            source_url: None,
            ssh_keys: Some(vec!["ssh-ed25519 BBB".into(), "ssh-rsa CCC".into()]),
            ssh_key_ids: None,
            initial_root_password: None,
            cloud_init_use_secret: None,
            template_id: Some("tpl-1".into()),
            labels: Some(json!({ "env": "dev", "tier": "silver" })),
            confidential: None,
            security_profile: None,
            runtime_pool_ref: None,
            custom_user_data: None,
            security_groups: None,
            exposure: None,
            static_network: None,
        }
    }

    #[test]
    fn merge_overwrites_core_fields_and_clears_template_id() {
        let t = base_template();
        let out = merge_create_vm_with_template(base_request(), &t);
        assert_eq!(out.cpu, 4);
        assert_eq!(out.memory, "8Gi");
        assert_eq!(out.disk, "40Gi");
        assert_eq!(out.image, "quay.io/img:latest");
        assert_eq!(out.network.as_deref(), Some("blue"));
        assert_eq!(out.auto_start, Some(false));
        assert_eq!(out.source_type.as_deref(), Some("container_disk"));
        assert!(out.template_id.is_none());
        assert_eq!(out.name, "vm1");
        assert_eq!(out.namespace.as_deref(), Some("ns1"));
    }

    #[test]
    fn merge_dedups_sorted_ssh_keys() {
        let t = base_template();
        let out = merge_create_vm_with_template(base_request(), &t);
        let keys = out.ssh_keys.expect("keys");
        assert_eq!(
            keys,
            vec![
                "ssh-ed25519 BBB".to_string(),
                "ssh-rsa AAA".to_string(),
                "ssh-rsa CCC".to_string(),
            ]
        );
    }

    #[test]
    fn merge_labels_request_wins_on_key_collision() {
        let t = base_template();
        let out = merge_create_vm_with_template(base_request(), &t);
        let labels = out.labels.expect("labels");
        assert_eq!(labels["team"], "a");
        assert_eq!(labels["tier"], "silver");
        assert_eq!(labels["env"], "dev");
    }

    #[test]
    fn merge_empty_template_source_type_defaults_to_container_disk() {
        let mut t = base_template();
        t.source_type = "".into();
        t.labels = json!({});
        let mut req = base_request();
        req.ssh_keys = None;
        req.labels = None;
        let out = merge_create_vm_with_template(req, &t);
        assert_eq!(out.source_type.as_deref(), Some("container_disk"));
        assert!(out.labels.is_none());
    }

    #[test]
    fn merge_uses_request_network_when_template_has_none() {
        let mut t = base_template();
        t.network = None;
        let out = merge_create_vm_with_template(base_request(), &t);
        assert_eq!(out.network.as_deref(), Some("default"));
    }
}
