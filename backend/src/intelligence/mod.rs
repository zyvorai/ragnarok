//! Intelligence engine — operational AI (deterministic collectors + ranked hypotheses).

pub mod baseline_worker;
pub mod collectors;
pub mod copilot;
pub mod engines;
pub mod explainable;
pub mod store;
pub mod types;

pub use copilot::CopilotOrchestrator;
pub use engines::{
    DigitalTwinEngine, DriftRemediationEngine, FederationEngine, ForecastEngine,
    HypothesisEngine, IncidentGraphBuilder, MigrationRiskEngine, PlacementEngine,
    RemediationEngine,
};
pub use types::{
    CopilotResponse, EvidenceRef, ExplainableRecommendation, Hypothesis, IncidentGraph,
    MigrationRiskAssessment, RawSignal,
};
