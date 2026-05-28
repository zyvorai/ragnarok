// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Shared intelligence engine types.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RollbackSafety {
    Safe,
    LowRisk,
    MediumRisk,
    HighRisk,
    Irreversible,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IntelligenceLabel {
    #[default]
    Heuristic,
    Learned,
    Correlated,
    LlmAssisted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceRef {
    pub kind: String,
    pub label: String,
    pub detail: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestedAction {
    pub action_type: String,
    pub description: String,
    pub params: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExplainableRecommendation {
    pub title: String,
    pub why: String,
    pub confidence: f64,
    pub evidence: Vec<EvidenceRef>,
    pub impact: String,
    pub rollback_safety: RollbackSafety,
    pub actions: Vec<SuggestedAction>,
    #[serde(default)]
    pub label: IntelligenceLabel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hypothesis {
    pub rank: u32,
    pub cause: String,
    pub confidence: f64,
    pub evidence: Vec<EvidenceRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InvestigationScopeKind {
    Vm,
    Incident,
    Cluster,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestigationScope {
    pub kind: InvestigationScopeKind,
    pub vm_id: Option<String>,
    pub incident_id: Option<String>,
    pub namespace: Option<String>,
    pub vm_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestigationStep {
    pub step: String,
    pub status: String,
    pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopilotResponse {
    pub question: String,
    pub scope: InvestigationScope,
    pub hypotheses: Vec<Hypothesis>,
    pub recommendations: Vec<ExplainableRecommendation>,
    pub trace: Vec<InvestigationStep>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub narrative: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterIntelligenceForecast {
    pub cpu_exhaustion_hours: Option<f64>,
    pub memory_exhaustion_hours: Option<f64>,
    pub storage_exhaustion_hours: Option<f64>,
    pub confidence: f64,
    pub drivers: Vec<String>,
    pub recommendations: Vec<ExplainableRecommendation>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MigrationRiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationRiskAssessment {
    pub vm_id: String,
    pub risk_level: MigrationRiskLevel,
    pub predicted_downtime_sec: f64,
    pub bandwidth_required_bps: u64,
    pub rollback_confidence: f64,
    pub recommendations: Vec<ExplainableRecommendation>,
    pub evidence: Vec<EvidenceRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentGraphNode {
    pub id: String,
    pub kind: String,
    pub label: String,
    #[serde(default)]
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentGraphEdge {
    pub from: String,
    pub to: String,
    pub relation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentGraph {
    pub incident_id: String,
    pub nodes: Vec<IncidentGraphNode>,
    pub edges: Vec<IncidentGraphEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlacementScore {
    pub node_name: String,
    pub score: f64,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlacementResult {
    pub vm_id: String,
    pub candidates: Vec<PlacementScore>,
    pub recommendations: Vec<ExplainableRecommendation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftRemediationPlan {
    pub vm_id: String,
    pub impact: String,
    pub steps: Vec<String>,
    pub patch: Option<serde_json::Value>,
    pub rollback_simulation: String,
    pub recommendations: Vec<ExplainableRecommendation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TwinSimulationRequest {
    pub vm_id: String,
    pub cpu_cores: Option<u32>,
    pub memory_gi: Option<f64>,
    pub target_node: Option<String>,
    pub storage_class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TwinSimulationResult {
    pub vm_id: String,
    pub cpu_throttle_risk: f64,
    pub memory_pressure_risk: f64,
    pub migration_copy_time_sec: Option<f64>,
    pub recommendations: Vec<ExplainableRecommendation>,
    #[serde(default = "default_preview")]
    pub feature_status: String,
}

fn default_preview() -> String {
    "stable".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FederationSummary {
    pub clusters: Vec<FederationClusterSummary>,
    pub recommendations: Vec<ExplainableRecommendation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FederationClusterSummary {
    pub cluster_id: String,
    pub cluster_name: String,
    pub active_incidents: usize,
    pub total_vms: usize,
    pub cpu_usage_percent: f64,
    pub memory_usage_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewFeatureResponse {
    pub feature: String,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapacityOffer {
    pub pool_name: String,
    pub display_name: String,
    pub tee: String,
    pub runtime_class: String,
    pub available_nodes: u32,
    pub ready_nodes: u32,
    pub gpu: bool,
    pub region: Option<String>,
    pub tier: String,
    pub phase: String,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapacityMarketplace {
    pub offers: Vec<CapacityOffer>,
    pub recommendations: Vec<ExplainableRecommendation>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelfTuningSignal {
    pub id: String,
    pub severity: String,
    pub summary: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelfTuningStatus {
    pub mode: String,
    pub active_signals: Vec<SelfTuningSignal>,
    pub recommendations: Vec<ExplainableRecommendation>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardCatalogEntry {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category: String,
    pub prometheus_queries: Vec<String>,
    pub grafana_path: Option<String>,
}

/// Collector signal before ranking.
#[derive(Debug, Clone)]
pub struct RawSignal {
    pub cause: String,
    pub confidence: f64,
    pub evidence: Vec<EvidenceRef>,
    pub source: String,
}
