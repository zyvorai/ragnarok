use crate::error::{AppError, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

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
    db: SqlitePool,
}

impl TemplateService {
    pub fn new(db: SqlitePool) -> Self {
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
        let source_type = req.source_type.unwrap_or_else(|| "container_disk".to_string());
        let auto_start = req.auto_start.unwrap_or(true);
        let ssh_keys_str = serde_json::to_string(&req.ssh_keys.clone().unwrap_or_default())
            .unwrap_or_else(|_| "[]".to_string());
        let labels_str = serde_json::to_string(&req.labels.clone().unwrap_or(serde_json::json!({})))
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
                    Err(AppError::Conflict(format!("Template '{}' already exists", req.name)))
                } else {
                    Err(AppError::Internal(format!("Failed to create template: {}", e)))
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
