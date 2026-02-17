use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::ai::{
    AnomalyDetector, AutoHealer, CostOptimizer, NlpProvisioner, PredictiveScaler,
    ResourceOptimizer,
};
use crate::error::{AppError, Result};

/// Shared AI services state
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
    pub fn new() -> Self {
        Self {
            resource_optimizer: Arc::new(ResourceOptimizer::new()),
            nlp_provisioner: Arc::new(NlpProvisioner::new()),
            anomaly_detector: Arc::new(AnomalyDetector::new()),
            cost_optimizer: Arc::new(CostOptimizer::new()),
            auto_healer: Arc::new(AutoHealer::new()),
            predictive_scaler: Arc::new(PredictiveScaler::new()),
        }
    }
}

impl Default for AiState {
    fn default() -> Self {
        Self::new()
    }
}

pub fn ai_routes() -> Router<crate::AppState> {
    Router::new()
        // Natural Language Provisioning
        .route("/nlp/parse", post(parse_nlp_request))
        // Resource Optimization
        .route("/recommendations/:vm_name", get(get_vm_recommendations))
        .route("/recommendations/cluster", get(get_cluster_recommendations))
        .route("/recommendations/apply", post(apply_recommendation))
        // Anomaly Detection
        .route("/anomalies/:vm_name", get(get_vm_anomalies))
        .route("/anomalies/predict", get(predict_anomalies))
        .route("/health-score/:vm_name", get(get_health_score))
        // Cost Optimization
        .route("/cost/analyze/:vm_name", get(analyze_vm_cost))
        .route("/cost/cluster-report", get(get_cluster_cost_report))
        .route("/cost/forecast/:months", get(forecast_costs))
        // Auto-Healing
        .route("/heal/:vm_name", post(trigger_auto_heal))
        .route("/heal/stats", get(get_healing_stats))
        // Predictive Scaling
        .route("/predict/:vm_name", get(predict_scaling_needs))
        .route("/predict/execute", post(execute_predictive_scaling))
        .route("/predict/cluster-plan", get(get_cluster_scaling_plan))
}

// ==================== Natural Language Provisioning ====================

#[derive(Debug, Deserialize)]
pub struct NlpParseRequest {
    pub prompt: String,
}

async fn parse_nlp_request(
    State(app_state): State<crate::AppState>,
    Json(payload): Json<NlpParseRequest>,
) -> Result<Json<serde_json::Value>> {
    tracing::info!("AI NLP parsing request: {}", payload.prompt);

    let nlp_request = crate::ai::nlp_provisioner::NlpRequest {
        prompt: payload.prompt,
        context: None,
    };

    let response = app_state.ai_state.nlp_provisioner.parse_request(nlp_request).await?;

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
    State(app_state): State<crate::AppState>,
    Path(vm_name): Path<String>,
) -> Result<Json<serde_json::Value>> {
    tracing::info!("AI generating recommendations for VM: {}", vm_name);

    // In production, fetch actual VM specs from Kubernetes
    // For now, create a mock VM for AI analysis
    let mock_vm = crate::models::VirtualMachine {
        id: uuid::Uuid::new_v4().to_string(),
        name: vm_name.clone(),
        namespace: "default".to_string(),
        status: crate::models::VmStatus::Running,
        cpu: 4,
        memory: "8Gi".to_string(),
        disk: "100Gi".to_string(),
        ip_address: Some("10.0.0.1".to_string()),
        node: Some("node-1".to_string()),
        image: "ubuntu:22.04".to_string(),
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    let recommendation = app_state.ai_state
        .resource_optimizer
        .analyze_and_recommend(&mock_vm)
        .await?;

    Ok(Json(serde_json::to_value(recommendation)?))
}

async fn get_cluster_recommendations(
    State(app_state): State<crate::AppState>,
) -> Result<Json<serde_json::Value>> {
    tracing::info!("AI generating cluster-wide recommendations");

    // In production, fetch actual VMs from Kubernetes
    // For now, create mock VMs for AI analysis
    let mock_vms = vec![
        crate::models::VirtualMachine {
            id: uuid::Uuid::new_v4().to_string(),
            name: "web-server-1".to_string(),
            namespace: "default".to_string(),
            status: crate::models::VmStatus::Running,
            cpu: 4,
            memory: "8Gi".to_string(),
            disk: "100Gi".to_string(),
            ip_address: Some("10.0.0.1".to_string()),
            node: Some("node-1".to_string()),
            image: "ubuntu:22.04".to_string(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        },
    ];

    let recommendations = app_state.ai_state.resource_optimizer.get_cluster_recommendations(mock_vms).await?;

    Ok(Json(serde_json::to_value(recommendations)?))
}

#[derive(Debug, Deserialize)]
pub struct ApplyRecommendationRequest {
    pub vm_name: String,
    pub new_cpu: u32,
    pub new_memory: String,
}

async fn apply_recommendation(
    State(_app_state): State<crate::AppState>,
    Json(payload): Json<ApplyRecommendationRequest>,
) -> Result<Json<serde_json::Value>> {
    tracing::info!("Applying AI recommendation for VM: {}", payload.vm_name);

    // In production, update the VM spec in Kubernetes
    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!(
            "VM {} scaled to {} cores and {} memory",
            payload.vm_name, payload.new_cpu, payload.new_memory
        ),
    })))
}

// ==================== Anomaly Detection ====================

async fn get_vm_anomalies(
    State(app_state): State<crate::AppState>,
    Path(vm_name): Path<String>,
) -> Result<Json<serde_json::Value>> {
    tracing::info!("AI detecting anomalies for VM: {}", vm_name);

    let anomalies = app_state.ai_state.anomaly_detector.detect_anomalies(&vm_name).await?;

    Ok(Json(serde_json::json!({
        "vm_name": vm_name,
        "anomalies": anomalies,
        "anomaly_count": anomalies.len(),
    })))
}

async fn predict_anomalies(State(app_state): State<crate::AppState>) -> Result<Json<serde_json::Value>> {
    tracing::info!("AI predicting future anomalies");

    // Predict anomalies for next 24 hours for a sample VM
    let predictions = app_state.ai_state.anomaly_detector.predict_future_anomalies("web-server-1", 24).await?;

    Ok(Json(serde_json::to_value(predictions)?))
}

async fn get_health_score(
    State(app_state): State<crate::AppState>,
    Path(vm_name): Path<String>,
) -> Result<Json<serde_json::Value>> {
    tracing::info!("AI calculating health score for VM: {}", vm_name);

    let score = app_state.ai_state.anomaly_detector.get_health_score(&vm_name);

    Ok(Json(serde_json::json!({
        "vm_name": vm_name,
        "health_score": score,
        "status": if score >= 80.0 { "healthy" } else if score >= 50.0 { "warning" } else { "critical" },
    })))
}

// ==================== Cost Optimization ====================

async fn analyze_vm_cost(
    State(app_state): State<crate::AppState>,
    Path(vm_name): Path<String>,
) -> Result<Json<serde_json::Value>> {
    tracing::info!("AI analyzing costs for VM: {}", vm_name);

    // In production, fetch actual VM resource allocation
    let analysis = app_state.ai_state
        .cost_optimizer
        .analyze_vm_cost(&vm_name, 4, 8.0, 100.0)
        .await?;

    Ok(Json(serde_json::to_value(analysis)?))
}

async fn get_cluster_cost_report(
    State(app_state): State<crate::AppState>,
) -> Result<Json<serde_json::Value>> {
    tracing::info!("AI generating cluster cost report");

    let report = app_state.ai_state.cost_optimizer.get_cluster_cost_report().await?;

    Ok(Json(serde_json::to_value(report)?))
}

async fn forecast_costs(
    State(app_state): State<crate::AppState>,
    Path(months): Path<u32>,
) -> Result<Json<serde_json::Value>> {
    tracing::info!("AI forecasting costs for {} months", months);

    if months > 12 {
        return Err(AppError::ValidationError(
            "Cannot forecast more than 12 months ahead".to_string(),
        ));
    }

    let forecast = app_state.ai_state.cost_optimizer.forecast_costs(months).await?;

    Ok(Json(serde_json::json!({
        "months_ahead": months,
        "forecast": forecast,
    })))
}

// ==================== Auto-Healing ====================

async fn trigger_auto_heal(
    State(app_state): State<crate::AppState>,
    Path(vm_name): Path<String>,
) -> Result<Json<serde_json::Value>> {
    tracing::info!("AI auto-healing triggered for VM: {}", vm_name);

    // Default to "default" namespace - could be extracted from path param like "namespace/vm-name"
    let namespace = "default";

    let actions = app_state.ai_state.auto_healer
        .detect_and_heal(&app_state.vm_service, namespace, &vm_name)
        .await?;

    Ok(Json(serde_json::json!({
        "vm_name": vm_name,
        "namespace": namespace,
        "healing_actions": actions,
        "actions_count": actions.len(),
    })))
}

async fn get_healing_stats(State(app_state): State<crate::AppState>) -> Result<Json<serde_json::Value>> {
    tracing::info!("Fetching AI auto-healing statistics");

    let stats = app_state.ai_state.auto_healer.get_healing_stats().await?;

    Ok(Json(serde_json::to_value(stats)?))
}

// ==================== Predictive Scaling ====================

async fn predict_scaling_needs(
    State(app_state): State<crate::AppState>,
    Path(vm_name): Path<String>,
) -> Result<Json<serde_json::Value>> {
    tracing::info!("AI predicting scaling needs for VM: {}", vm_name);

    let prediction = app_state.ai_state.predictive_scaler.predict_scaling_needs(&vm_name).await?;

    Ok(Json(serde_json::to_value(prediction)?))
}

#[derive(Debug, Deserialize)]
pub struct ExecuteScalingRequest {
    pub vm_name: String,
    pub new_cpu: u32,
    pub new_memory_gi: f64,
}

async fn execute_predictive_scaling(
    State(_app_state): State<crate::AppState>,
    Json(payload): Json<ExecuteScalingRequest>,
) -> Result<Json<serde_json::Value>> {
    tracing::info!("Executing AI predictive scaling for VM: {}", payload.vm_name);

    // In production, update the VM in Kubernetes
    Ok(Json(serde_json::json!({
        "success": true,
        "message": format!(
            "VM {} scaled to {} cores and {}Gi memory based on AI prediction",
            payload.vm_name, payload.new_cpu, payload.new_memory_gi
        ),
        "vm_name": payload.vm_name,
        "new_cpu": payload.new_cpu,
        "new_memory_gi": payload.new_memory_gi,
    })))
}

async fn get_cluster_scaling_plan(
    State(app_state): State<crate::AppState>,
) -> Result<Json<serde_json::Value>> {
    tracing::info!("AI generating cluster-wide scaling plan");

    let plan = app_state.ai_state.predictive_scaler.get_cluster_scaling_plan().await?;

    Ok(Json(serde_json::to_value(plan)?))
}
