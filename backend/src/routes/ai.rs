// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

use axum::{
    extract::{Path, Query, State},
    response::Json,
    routing::{get, post},
    Extension, Router,
};
use crate::services::auth_service::Claims;
use serde::Deserialize;
use std::sync::Arc;

use crate::ai::{
    AnomalyDetector, AutoHealer, CostOptimizer, NlpProvisioner, PredictiveScaler, ResourceOptimizer,
};
use crate::error::{AppError, Result};
use crate::models::VirtualMachine;
use crate::routes::vm_list_scope_for_claims;

#[derive(Clone)]
pub struct AiState {
    pub resource_optimizer: Arc<ResourceOptimizer>,
    pub nlp_provisioner: Arc<NlpProvisioner>,
    pub anomaly_detector: Arc<AnomalyDetector>,
    pub cost_optimizer: Arc<CostOptimizer>,
    pub auto_healer: Arc<AutoHealer>,
    pub predictive_scaler: Arc<PredictiveScaler>,
}

impl AiState {
    pub fn new(config: &crate::config::Config) -> Self {
        tracing::debug!("Initializing AiState with all AI modules");
        let state = Self {
            resource_optimizer: Arc::new(ResourceOptimizer::new()),
            nlp_provisioner: Arc::new(NlpProvisioner::new(config)),
            anomaly_detector: Arc::new(AnomalyDetector::new()),
            cost_optimizer: Arc::new(CostOptimizer::new()),
            auto_healer: Arc::new(AutoHealer::new()),
            predictive_scaler: Arc::new(PredictiveScaler::new()),
        };
        tracing::debug!("AiState initialized: resource_optimizer, nlp_provisioner, anomaly_detector, cost_optimizer, auto_healer, predictive_scaler");
        state
    }
}

async fn list_vms_for_claims(
    state: &crate::AppState,
    claims: &Claims,
) -> Result<Vec<VirtualMachine>> {
    let scope = vm_list_scope_for_claims(claims, &state.config.default_namespace);
    state.vm_service.list_vms_with_scope(None, scope).await
}

pub fn ai_routes() -> (Router<crate::AppState>, Router<crate::AppState>) {
    let read_routes = Router::new()
        .route("/nlp/parse", post(parse_nlp_request))  // parse is read-like, but POST for body
        .route("/recommendations/{vm_name}", get(get_vm_recommendations))
        .route("/recommendations/cluster", get(get_cluster_recommendations))
        .route("/anomalies", get(get_batch_anomalies))
        .route("/anomalies/{vm_name}", get(get_vm_anomalies))
        .route("/anomalies/predict", get(predict_anomalies))
        .route("/health-score/{vm_name}", get(get_health_score))
        .route("/cost/analyze/{vm_name}", get(analyze_vm_cost))
        .route("/cost/cluster-report", get(get_cluster_cost_report))
        .route("/cost/forecast/{months}", get(forecast_costs))
        .route("/heal/stats", get(get_healing_stats))
        .route("/predict/{vm_name}", get(predict_scaling_needs))
        .route("/predict/cluster-plan", get(get_cluster_scaling_plan));

    let write_routes = Router::new()
        .route("/recommendations/apply", post(apply_recommendation))
        .route("/heal/{vm_name}", post(trigger_auto_heal))
        .route("/predict/execute", post(execute_predictive_scaling));

    (read_routes, write_routes)
}

fn parse_vm_path(
    path: &str,
    default_ns: &str,
    claims: &Claims,
) -> crate::error::Result<(String, String)> {
    crate::routes::parse_vm_id_for_claims(path, default_ns, claims)
}

// ==================== NLP ====================

#[derive(Debug, Deserialize)]
pub struct NlpParseRequest {
    pub prompt: String,
    #[serde(default)]
    pub ssh_keys: Option<Vec<String>>,
    #[serde(default)]
    pub initial_root_password: Option<String>,
    #[serde(default)]
    pub cloud_init_use_secret: Option<bool>,
}

async fn parse_nlp_request(
    State(app_state): State<crate::AppState>,
    Json(payload): Json<NlpParseRequest>,
) -> Result<Json<serde_json::Value>> {
    if payload.prompt.trim().is_empty() {
        return Err(AppError::ValidationError(
            "Prompt cannot be empty".to_string(),
        ));
    }
    if payload.prompt.len() > 2000 {
        return Err(AppError::ValidationError(
            "Prompt must be 2000 characters or fewer".to_string(),
        ));
    }
    tracing::debug!("AI NLP parse request: {}", payload.prompt);
    let nlp_request = crate::ai::nlp_provisioner::NlpRequest {
        prompt: payload.prompt,
        context: None,
        ssh_keys: payload.ssh_keys,
        initial_root_password: payload.initial_root_password,
        cloud_init_use_secret: payload.cloud_init_use_secret,
    };

    let response = app_state
        .ai_state
        .nlp_provisioner
        .parse_request(nlp_request)
        .await?;

    tracing::debug!(
        "NLP parse result: intent='{}' confidence={:.1}% warnings={}",
        response.understood_intent,
        response.confidence,
        response.warnings.len()
    );
    Ok(Json(serde_json::json!({
        "understood_intent": response.understood_intent,
        "parsed_request": response.parsed_request,
        "confidence": response.confidence,
        "warnings": response.warnings,
        "suggested_command": response.suggested_command,
    })))
}

// ==================== Resource Optimization ====================

async fn get_vm_recommendations(
    State(s): State<crate::AppState>,
    Extension(claims): Extension<Claims>,
    Path(vm_name): Path<String>,
) -> Result<Json<serde_json::Value>> {
    tracing::debug!("AI recommendations for VM: {}", vm_name);
    let (namespace, name) = parse_vm_path(&vm_name, &s.config.default_namespace, &claims)?;
    tracing::debug!(
        "Fetching VM {}/{} for recommendation analysis",
        namespace,
        name
    );
    let vm = s.vm_service.get_vm(None, &namespace, &name).await?;
    tracing::debug!(
        "VM fetched: cpu={} memory={}, running analysis",
        vm.cpu,
        vm.memory
    );
    let rec = s
        .ai_state
        .resource_optimizer
        .analyze_and_recommend(&vm, &s.metrics_service)
        .await?;
    tracing::debug!(
        "Recommendation for {}: cpu={}->{} memory={}->{} confidence={:.1}%",
        vm_name,
        rec.current_cpu,
        rec.recommended_cpu,
        rec.current_memory,
        rec.recommended_memory,
        rec.confidence
    );
    Ok(Json(serde_json::to_value(rec)?))
}

async fn get_cluster_recommendations(
    State(s): State<crate::AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<serde_json::Value>> {
    tracing::debug!("AI cluster recommendations requested");
    let vms = list_vms_for_claims(&s, &claims).await?;
    let recommendations = s
        .ai_state
        .resource_optimizer
        .get_cluster_recommendations(vms, &s.metrics_service)
        .await?;
    tracing::debug!(
        "Generated {} cluster recommendations",
        recommendations.len()
    );
    Ok(Json(serde_json::json!({
        "recommendations": recommendations,
        "count": recommendations.len(),
    })))
}

#[derive(Debug, Deserialize)]
pub struct ApplyRecommendationRequest {
    pub vm_name: String,
    pub new_cpu: u32,
    pub new_memory: String,
}

async fn apply_recommendation(
    State(s): State<crate::AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<ApplyRecommendationRequest>,
) -> Result<Json<serde_json::Value>> {
    let (namespace, name) = parse_vm_path(&payload.vm_name, &s.config.default_namespace, &claims)?;
    tracing::debug!(
        "Applying recommendation to {}/{}: cpu={} memory={}",
        namespace,
        name,
        payload.new_cpu,
        payload.new_memory
    );

    // Validate inputs
    if payload.new_cpu == 0 || payload.new_cpu > 64 {
        return Err(AppError::ValidationError(
            "CPU must be between 1 and 64".to_string(),
        ));
    }

    crate::routes::validate_memory_format(&payload.new_memory)?;

    // Update the VM spec with new resource allocation
    let client = s.vm_service.kube_client(None).await?;
    let api: kube::Api<crate::kube::virt::VirtualMachine> =
        kube::Api::namespaced(client, &namespace);
    let mut vm = api
        .get(&name)
        .await
        .map_err(|e| AppError::NotFound(format!("VM {}/{} not found: {}", namespace, name, e)))?;

    vm.spec.template.spec.domain.resources.requests.cpu = payload.new_cpu.to_string();
    vm.spec.template.spec.domain.resources.requests.memory = payload.new_memory.clone();

    api.replace(&name, &kube::api::PostParams::default(), &vm)
        .await?;

    tracing::info!(
        "Applied recommendation: {}/{} scaled to {} CPU, {} memory",
        namespace,
        name,
        payload.new_cpu,
        payload.new_memory
    );

    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!(
            "VM {} scaled to {} cores and {} memory",
            payload.vm_name, payload.new_cpu, payload.new_memory
        ),
        "namespace": namespace,
        "name": name,
    })))
}

// ==================== Anomaly Detection ====================

#[derive(Debug, Deserialize)]
struct BatchAnomalyQuery {
    vm_names: String,
}

async fn get_batch_anomalies(
    State(s): State<crate::AppState>,
    Query(query): Query<BatchAnomalyQuery>,
) -> Result<Json<serde_json::Value>> {
    let vm_names: Vec<&str> = query
        .vm_names
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if vm_names.len() > 50 {
        return Err(AppError::ValidationError(
            "Batch anomaly detection limited to 50 VMs per request".to_string(),
        ));
    }
    tracing::debug!(
        "Batch anomaly detection for {} VMs: {:?}",
        vm_names.len(),
        vm_names
    );
    let mut all_anomalies = Vec::new();
    let mut failed_vms: Vec<serde_json::Value> = Vec::new();
    for name in &vm_names {
        if let Err(e) = crate::routes::validate_k8s_name(name, "VM name") {
            failed_vms.push(serde_json::json!({
                "vm_name": name,
                "error": e.to_string(),
            }));
            continue;
        }
        match s
            .ai_state
            .anomaly_detector
            .detect_anomalies(name, &s.metrics_service)
            .await
        {
            Ok(anomalies) => {
                tracing::debug!("VM '{}': {} anomalies detected", name, anomalies.len());
                all_anomalies.extend(anomalies);
            }
            Err(e) => {
                tracing::warn!("Anomaly detection failed for VM '{}': {}", name, e);
                failed_vms.push(serde_json::json!({
                    "vm_name": name,
                    "error": e.to_string(),
                }));
            }
        }
    }
    tracing::debug!(
        "Batch anomaly result: {} total anomalies across {} VMs ({} failed)",
        all_anomalies.len(),
        vm_names.len(),
        failed_vms.len()
    );
    Ok(Json(serde_json::json!({
        "anomalies": all_anomalies,
        "anomaly_count": all_anomalies.len(),
        "analyzed_vms": vm_names.len(),
        "failed_vms": failed_vms,
        "failed_count": failed_vms.len(),
    })))
}

async fn get_vm_anomalies(
    State(s): State<crate::AppState>,
    Extension(claims): Extension<Claims>,
    Path(vm_name): Path<String>,
) -> Result<Json<serde_json::Value>> {
    let _ = parse_vm_path(&vm_name, &s.config.default_namespace, &claims)?;
    tracing::debug!("AI anomaly detection for VM: {}", vm_name);
    let anomalies = s
        .ai_state
        .anomaly_detector
        .detect_anomalies(&vm_name, &s.metrics_service)
        .await?;
    tracing::debug!(
        "VM {} anomaly result: {} anomalies detected",
        vm_name,
        anomalies.len()
    );
    Ok(Json(serde_json::json!({
        "vm_name": vm_name,
        "anomalies": anomalies,
        "anomaly_count": anomalies.len(),
    })))
}

async fn predict_anomalies(
    State(s): State<crate::AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<serde_json::Value>> {
    tracing::debug!("AI predicting anomalies");
    let vms = list_vms_for_claims(&s, &claims).await.unwrap_or_default();
    if vms.is_empty() {
        return Err(AppError::ValidationError(
            "No VMs found to predict anomalies for".to_string(),
        ));
    }
    let mut all_predictions = Vec::new();
    for vm in &vms {
        let vm_name = vm.name.as_str();
        tracing::debug!("Predicting anomalies for VM: {}", vm_name);
        match s
            .ai_state
            .anomaly_detector
            .predict_future_anomalies(vm_name, 24, &s.metrics_service)
            .await
        {
            Ok(predictions) => all_predictions.push(serde_json::json!({
                "vm_name": vm_name,
                "predictions": predictions,
            })),
            Err(e) => {
                tracing::warn!("Anomaly prediction failed for VM '{}': {}", vm_name, e);
            }
        }
    }
    Ok(Json(serde_json::json!({
        "predictions": all_predictions,
        "analyzed_vms": vms.len(),
    })))
}

async fn get_health_score(
    State(s): State<crate::AppState>,
    Extension(claims): Extension<Claims>,
    Path(vm_name): Path<String>,
) -> Result<Json<serde_json::Value>> {
    let _ = parse_vm_path(&vm_name, &s.config.default_namespace, &claims)?;
    tracing::debug!("AI health score for VM: {}", vm_name);
    let score = s
        .ai_state
        .anomaly_detector
        .get_health_score(&vm_name, &s.metrics_service)
        .await;
    tracing::debug!("VM {} health score: {:.1}", vm_name, score);
    Ok(Json(serde_json::json!({
        "vm_name": vm_name,
        "health_score": score,
        "status": if score >= 80.0 { "healthy" } else if score >= 50.0 { "warning" } else { "critical" },
    })))
}

// ==================== Cost Optimization ====================

async fn analyze_vm_cost(
    State(s): State<crate::AppState>,
    Extension(claims): Extension<Claims>,
    Path(vm_name): Path<String>,
) -> Result<Json<serde_json::Value>> {
    tracing::debug!("AI cost analysis for VM: {}", vm_name);
    let (namespace, name) = parse_vm_path(&vm_name, &s.config.default_namespace, &claims)?;
    let vm = s.vm_service.get_vm(None, &namespace, &name).await?;
    let memory_gb = crate::ai::resource_optimizer::parse_memory(&vm.memory);
    let disk_gb = crate::ai::resource_optimizer::parse_disk_size(&vm.disk);
    tracing::debug!(
        "Cost analysis inputs: cpu={} mem={:.1}Gi disk={:.1}Gi",
        vm.cpu,
        memory_gb,
        disk_gb
    );
    let analysis = s
        .ai_state
        .cost_optimizer
        .analyze_vm_cost(&vm.name, vm.cpu, memory_gb, disk_gb)
        .await?;
    tracing::debug!(
        "Cost analysis result: ${:.2}/month, ${:.2} potential savings ({:.1}%)",
        analysis.current_monthly_cost,
        analysis.potential_savings,
        analysis.savings_percentage
    );
    Ok(Json(serde_json::to_value(analysis)?))
}

async fn get_cluster_cost_report(
    State(s): State<crate::AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<serde_json::Value>> {
    tracing::debug!("AI cluster cost report requested");
    let vms = list_vms_for_claims(&s, &claims).await?;
    tracing::debug!("Generating cost report for {} VMs", vms.len());
    let report = s
        .ai_state
        .cost_optimizer
        .get_cluster_cost_report(&vms)
        .await?;
    tracing::debug!(
        "Cluster cost report: ${:.2}/month total, ${:.2} potential savings",
        report.total_monthly_cost,
        report.total_potential_savings
    );
    Ok(Json(serde_json::to_value(report)?))
}

async fn forecast_costs(
    State(s): State<crate::AppState>,
    Path(months): Path<u32>,
) -> Result<Json<serde_json::Value>> {
    tracing::debug!("AI cost forecast for {} months", months);
    if months == 0 || months > 12 {
        tracing::debug!("Invalid forecast months: {}", months);
        return Err(AppError::ValidationError(
            "Forecast months must be between 1 and 12".to_string(),
        ));
    }
    let forecast = s.ai_state.cost_optimizer.forecast_costs(months).await?;
    tracing::debug!("Forecast generated: {} data points", forecast.len());
    Ok(Json(serde_json::json!({
        "months_ahead": months,
        "forecast": forecast,
    })))
}

// ==================== Auto-Healing ====================

async fn trigger_auto_heal(
    State(s): State<crate::AppState>,
    Extension(claims): Extension<Claims>,
    Path(vm_name): Path<String>,
) -> Result<Json<serde_json::Value>> {
    tracing::debug!("AI auto-heal triggered for VM: {}", vm_name);
    let (namespace, name) = parse_vm_path(&vm_name, &s.config.default_namespace, &claims)?;
    let actions = s
        .ai_state
        .auto_healer
        .detect_and_heal(&s.vm_service, &s.metrics_service, &namespace, &name)
        .await?;
    tracing::debug!(
        "Auto-heal completed: {} actions for {}/{}",
        actions.len(),
        namespace,
        name
    );
    Ok(Json(serde_json::json!({
        "vm_name": name,
        "namespace": namespace,
        "healing_actions": actions,
        "actions_count": actions.len(),
    })))
}

async fn get_healing_stats(State(s): State<crate::AppState>) -> Result<Json<serde_json::Value>> {
    tracing::debug!("AI healing stats requested");
    let stats = s.ai_state.auto_healer.get_healing_stats().await?;
    Ok(Json(stats))
}

// ==================== Predictive Scaling ====================

async fn predict_scaling_needs(
    State(s): State<crate::AppState>,
    Extension(claims): Extension<Claims>,
    Path(vm_name): Path<String>,
) -> Result<Json<serde_json::Value>> {
    let (namespace, name) = parse_vm_path(&vm_name, &s.config.default_namespace, &claims)?;
    tracing::debug!("AI scaling prediction for VM: {}", vm_name);
    let vm = s.vm_service.get_vm(None, &namespace, &name).await?;
    let memory_gi = crate::ai::resource_optimizer::parse_memory(&vm.memory);
    let prediction = s
        .ai_state
        .predictive_scaler
        .predict_scaling_needs(&vm_name, vm.cpu, memory_gi, &s.metrics_service)
        .await?;
    tracing::debug!(
        "Scaling prediction for {}: cpu={:.1}% mem={:.1}% confidence={:.1}% trigger={:?}",
        vm_name,
        prediction.predicted_cpu_usage,
        prediction.predicted_memory_usage,
        prediction.confidence,
        prediction.scaling_trigger_time
    );
    Ok(Json(serde_json::to_value(prediction)?))
}

#[derive(Debug, Deserialize)]
pub struct ExecuteScalingRequest {
    pub vm_name: String,
    pub new_cpu: u32,
    pub new_memory_gi: f64,
}

async fn execute_predictive_scaling(
    State(s): State<crate::AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<ExecuteScalingRequest>,
) -> Result<Json<serde_json::Value>> {
    let (namespace, name) = parse_vm_path(&payload.vm_name, &s.config.default_namespace, &claims)?;
    tracing::debug!(
        "Execute predictive scaling: {}/{} -> cpu={} mem={}Gi",
        namespace,
        name,
        payload.new_cpu,
        payload.new_memory_gi
    );

    if payload.new_cpu == 0 || payload.new_cpu > 64 {
        tracing::debug!("Invalid CPU value: {}", payload.new_cpu);
        return Err(AppError::ValidationError(
            "CPU must be between 1 and 64".to_string(),
        ));
    }
    if payload.new_memory_gi <= 0.0 || payload.new_memory_gi > 64.0 {
        tracing::debug!("Invalid memory value: {}Gi", payload.new_memory_gi);
        return Err(AppError::ValidationError(
            "Memory must be greater than 0 and at most 64 Gi".to_string(),
        ));
    }

    let client = s.vm_service.kube_client(None).await?;
    let api: kube::Api<crate::kube::virt::VirtualMachine> =
        kube::Api::namespaced(client, &namespace);
    let mut vm = api
        .get(&name)
        .await
        .map_err(|e| AppError::NotFound(format!("VM {}/{} not found: {}", namespace, name, e)))?;

    vm.spec.template.spec.domain.resources.requests.cpu = payload.new_cpu.to_string();
    // Convert fractional Gi to Mi for valid K8s resource format
    let memory_str = if payload.new_memory_gi.fract() == 0.0 {
        format!("{}Gi", payload.new_memory_gi as u64)
    } else {
        format!("{}Mi", (payload.new_memory_gi * 1024.0).round() as u64)
    };
    vm.spec.template.spec.domain.resources.requests.memory = memory_str;

    api.replace(&name, &kube::api::PostParams::default(), &vm)
        .await?;

    tracing::info!(
        "Predictive scaling applied: {}/{} scaled to {} CPU, {}Gi memory",
        namespace,
        name,
        payload.new_cpu,
        payload.new_memory_gi
    );

    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!(
            "VM {} scaled to {} cores and {}Gi memory",
            payload.vm_name, payload.new_cpu, payload.new_memory_gi
        ),
        "namespace": namespace,
        "name": name,
        "new_cpu": payload.new_cpu,
        "new_memory_gi": payload.new_memory_gi,
    })))
}

async fn get_cluster_scaling_plan(
    State(s): State<crate::AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<serde_json::Value>> {
    tracing::debug!("AI cluster scaling plan requested");
    let vms = list_vms_for_claims(&s, &claims).await.unwrap_or_default();
    let vm_data: Vec<(String, u32, f64)> = vms
        .iter()
        .map(|v| {
            let mem_gi = crate::ai::resource_optimizer::parse_memory(&v.memory);
            (v.name.clone(), v.cpu, mem_gi)
        })
        .collect();
    tracing::debug!("Scaling plan for {} VMs", vm_data.len());
    let plan = s
        .ai_state
        .predictive_scaler
        .get_cluster_scaling_plan(&vm_data, &s.metrics_service)
        .await?;
    Ok(Json(serde_json::to_value(plan)?))
}
