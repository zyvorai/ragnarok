// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use kube::api::{Api, ApiResource, DynamicObject, GroupVersionKind, ListParams, PostParams};
use kube::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::error::{AppError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VeleroBackupSummary {
    pub name: String,
    pub namespace: String,
    pub phase: Option<String>,
    pub created_at: Option<String>,
}

fn backup_gvk() -> GroupVersionKind {
    GroupVersionKind::gvk("velero.io", "v1", "Backup")
}

fn restore_gvk() -> GroupVersionKind {
    GroupVersionKind::gvk("velero.io", "v1", "Restore")
}

fn schedule_gvk() -> GroupVersionKind {
    GroupVersionKind::gvk("velero.io", "v1", "Schedule")
}

fn schedule_api_resource() -> ApiResource {
    ApiResource::from_gvk(&schedule_gvk())
}

fn backup_api_resource() -> ApiResource {
    ApiResource::from_gvk(&backup_gvk())
}

fn restore_api_resource() -> ApiResource {
    ApiResource::from_gvk(&restore_gvk())
}

pub struct VeleroService;

impl VeleroService {
    pub async fn list_backups(client: Client, velero_ns: &str) -> Result<Vec<VeleroBackupSummary>> {
        let api = Api::<DynamicObject>::namespaced_with(client, velero_ns, &backup_api_resource());
        let list = api
            .list(&ListParams::default())
            .await
            .map_err(map_velero_err)?;

        Ok(list
            .items
            .into_iter()
            .filter_map(|obj| {
                let name = obj.metadata.name?;
                let phase = obj
                    .data
                    .get("status")
                    .and_then(|s| s.get("phase"))
                    .and_then(|p| p.as_str())
                    .map(String::from);
                let created_at = obj
                    .metadata
                    .creation_timestamp
                    .map(|t| crate::kube::jiff_compat::jiff_to_rfc3339(&t.0));
                Some(VeleroBackupSummary {
                    name,
                    namespace: velero_ns.to_string(),
                    phase,
                    created_at,
                })
            })
            .collect())
    }

    pub async fn create_backup(
        client: Client,
        velero_ns: &str,
        backup_name: &str,
        included_namespaces: &[String],
        label_selector: Option<&str>,
        ttl_hours: i64,
    ) -> Result<String> {
        let api = Api::<DynamicObject>::namespaced_with(client, velero_ns, &backup_api_resource());

        let mut spec = json!({
            "includedNamespaces": included_namespaces,
            "storageLocation": "default",
            "ttl": format!("{}h0m0s", ttl_hours.max(1)),
        });
        if let Some(sel) = label_selector.filter(|s| !s.is_empty()) {
            spec["labelSelector"] = json!({ "matchLabels": { "app": sel } });
        }

        let mut obj = DynamicObject::new(backup_name, &backup_api_resource());
        obj.metadata.namespace = Some(velero_ns.to_string());
        obj.data = spec;

        api.create(&PostParams::default(), &obj)
            .await
            .map_err(map_velero_err)?;

        Ok(backup_name.to_string())
    }

    /// Create a Velero Restore from an existing Backup.
    pub async fn create_restore(
        client: Client,
        velero_ns: &str,
        restore_name: &str,
        backup_name: &str,
        included_namespaces: &[String],
    ) -> Result<String> {
        let api = Api::<DynamicObject>::namespaced_with(client, velero_ns, &restore_api_resource());

        let spec = json!({
            "backupName": backup_name,
            "includedNamespaces": included_namespaces,
        });

        let mut obj = DynamicObject::new(restore_name, &restore_api_resource());
        obj.metadata.namespace = Some(velero_ns.to_string());
        obj.data = spec;

        api.create(&PostParams::default(), &obj)
            .await
            .map_err(map_velero_err)?;

        Ok(restore_name.to_string())
    }

    /// Create or replace a Velero Schedule CR for a backup policy.
    pub async fn upsert_schedule(
        client: Client,
        velero_ns: &str,
        schedule_name: &str,
        cron: &str,
        included_namespaces: &[String],
        label_selector: Option<&str>,
        ttl_hours: i64,
    ) -> Result<()> {
        let api =
            Api::<DynamicObject>::namespaced_with(client, velero_ns, &schedule_api_resource());

        let mut template = json!({
            "includedNamespaces": included_namespaces,
            "storageLocation": "default",
            "ttl": format!("{}h0m0s", ttl_hours.max(1)),
        });
        if let Some(sel) = label_selector.filter(|s| !s.is_empty()) {
            template["labelSelector"] = json!({ "matchLabels": { "app": sel } });
        }

        let spec = json!({
            "schedule": cron,
            "template": template,
        });

        let mut obj = DynamicObject::new(schedule_name, &schedule_api_resource());
        obj.metadata.namespace = Some(velero_ns.to_string());
        obj.data = spec.clone();

        match api.get(schedule_name).await {
            Ok(existing) => {
                let mut updated = existing;
                updated.data = spec.clone();
                api.replace(schedule_name, &PostParams::default(), &updated)
                    .await
                    .map_err(map_velero_err)?;
            }
            Err(kube::Error::Api(a)) if a.code == 404 => {
                api.create(&PostParams::default(), &obj)
                    .await
                    .map_err(map_velero_err)?;
            }
            Err(e) => return Err(map_velero_err(e)),
        }
        Ok(())
    }

    pub async fn delete_schedule(
        client: Client,
        velero_ns: &str,
        schedule_name: &str,
    ) -> Result<()> {
        let api =
            Api::<DynamicObject>::namespaced_with(client, velero_ns, &schedule_api_resource());
        let _ = api
            .delete(schedule_name, &kube::api::DeleteParams::default())
            .await;
        Ok(())
    }

    pub async fn list_restores(
        client: Client,
        velero_ns: &str,
    ) -> Result<Vec<VeleroBackupSummary>> {
        let api = Api::<DynamicObject>::namespaced_with(client, velero_ns, &restore_api_resource());
        let list = api
            .list(&ListParams::default())
            .await
            .map_err(map_velero_err)?;

        Ok(list
            .items
            .into_iter()
            .filter_map(|obj| {
                let name = obj.metadata.name?;
                let phase = obj
                    .data
                    .get("status")
                    .and_then(|s| s.get("phase"))
                    .and_then(|p| p.as_str())
                    .map(String::from);
                let created_at = obj
                    .metadata
                    .creation_timestamp
                    .map(|t| crate::kube::jiff_compat::jiff_to_rfc3339(&t.0));
                Some(VeleroBackupSummary {
                    name,
                    namespace: velero_ns.to_string(),
                    phase,
                    created_at,
                })
            })
            .collect())
    }
}

fn map_velero_err(e: kube::Error) -> AppError {
    let msg = e.to_string();
    if msg.contains("not found")
        || msg.contains("No such")
        || msg.contains("the server could not find")
    {
        AppError::ValidationError(
            "Velero is not installed or Backup CRD is unavailable. Install Velero first.".into(),
        )
    } else {
        AppError::Internal(format!("Velero API error: {}", msg))
    }
}
