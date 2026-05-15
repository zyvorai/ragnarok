use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use serde::Deserialize;

use crate::error::AppError;
use crate::routes::validate_k8s_name;
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct ImportVmRequest {
    /// Import source type: "url" or "forklift"
    pub source_type: String,
    /// Name for the new VM
    pub name: String,
    /// Namespace (defaults to config default)
    pub namespace: Option<String>,
    /// Disk image URL (for source_type="url")
    pub source_url: Option<String>,
    /// Disk size for the imported VM
    pub disk_size: Option<String>,
    /// Storage class for the DataVolume
    pub storage_class: Option<String>,
    /// CPU cores
    pub cpu: Option<u32>,
    /// Memory (e.g., "4Gi")
    pub memory: Option<String>,
}

/// Import a VM from an external source (URL disk image or Forklift)
pub async fn import_vm(
    State(state): State<AppState>,
    Json(payload): Json<ImportVmRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    validate_k8s_name(&payload.name, "VM name")?;

    let namespace = payload
        .namespace
        .as_deref()
        .unwrap_or(&state.config.default_namespace);

    match payload.source_type.as_str() {
        "url" => {
            let source_url = payload.source_url.as_deref().ok_or_else(|| {
                AppError::ValidationError("source_url is required for URL import".to_string())
            })?;

            // Validate URL format to prevent injection
            if !source_url.starts_with("http://") && !source_url.starts_with("https://") {
                return Err(AppError::ValidationError(
                    "source_url must be an HTTP or HTTPS URL".to_string(),
                ));
            }
            if source_url.len() > 2048 {
                return Err(AppError::ValidationError(
                    "source_url must be 2048 characters or fewer".to_string(),
                ));
            }

            let disk_size = payload.disk_size.as_deref().unwrap_or("10Gi");
            let storage_class = payload.storage_class.as_deref().unwrap_or("standard");

            // Create a DataVolume CRD that imports from URL
            let dv_name = format!("{}-dv", payload.name);
            let dv = serde_json::json!({
                "apiVersion": "cdi.kubevirt.io/v1beta1",
                "kind": "DataVolume",
                "metadata": {
                    "name": dv_name,
                    "namespace": namespace,
                    "labels": {
                        "managed-by": "ragnarok"
                    }
                },
                "spec": {
                    "source": {
                        "http": {
                            "url": source_url
                        }
                    },
                    "pvc": {
                        "accessModes": ["ReadWriteOnce"],
                        "resources": {
                            "requests": {
                                "storage": disk_size
                            }
                        },
                        "storageClassName": storage_class
                    }
                }
            });

            // Create DataVolume via dynamic API
            let url = format!(
                "/apis/cdi.kubevirt.io/v1beta1/namespaces/{}/datavolumes",
                namespace
            );
            let body = serde_json::to_vec(&dv)
                .map_err(|e| AppError::Internal(format!("JSON serialization error: {}", e)))?;
            let request = http::Request::post(&url)
                .header("content-type", "application/json")
                .body(body)
                .map_err(|e| AppError::Internal(format!("Failed to build request: {}", e)))?;

            state
                .vm_service
                .client()
                .request_text(request)
                .await
                .map_err(|e| {
                    AppError::Internal(format!("Failed to create DataVolume: {}", e))
                })?;

            // Now create the VM referencing the DataVolume
            let cpu = payload.cpu.unwrap_or(2);
            let memory = payload.memory.as_deref().unwrap_or("4Gi");

            let vm_req = crate::models::CreateVmRequest {
                name: payload.name.clone(),
                namespace: Some(namespace.to_string()),
                cpu,
                memory: memory.to_string(),
                disk: disk_size.to_string(),
                image: String::new(),
                network: None,
                auto_start: Some(false),
                source_type: Some("datavolume".to_string()),
                pvc_name: None,
                datavolume_name: Some(dv_name.clone()),
                source_url: None,
                ssh_keys: None,
                initial_root_password: None,
                cloud_init_use_secret: None,
                template_id: None,
                labels: None,
            };

            let vm = state.vm_service.create_vm(vm_req, namespace).await?;

            tracing::info!(
                "Imported VM {} from URL {} (DataVolume: {})",
                payload.name,
                source_url,
                dv_name
            );

            Ok((
                StatusCode::CREATED,
                Json(serde_json::json!({
                    "status": "import_initiated",
                    "vm_name": vm.name,
                    "datavolume": dv_name,
                    "source_url": source_url,
                })),
            ))
        }
        "forklift" => {
            // Forklift import requires the Forklift operator to be installed.
            // This is a placeholder that documents the expected API shape.
            Err(AppError::ValidationError(
                "Forklift import requires the Forklift/MTV operator. Configure a Forklift Provider and Plan CRD manually.".to_string(),
            ))
        }
        other => Err(AppError::ValidationError(format!(
            "Unknown import source_type '{}'. Must be 'url' or 'forklift'",
            other
        ))),
    }
}
