// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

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
    CapacityMarketplaceEngine, DigitalTwinEngine, DriftRemediationEngine, FederationEngine,
    ForecastEngine, HypothesisEngine, IncidentGraphBuilder, MigrationRiskEngine, PlacementEngine,
    RemediationEngine, SelfTuningEngine,
};
pub use types::{
    CopilotResponse, EvidenceRef, ExplainableRecommendation, Hypothesis, IncidentGraph,
    MigrationRiskAssessment, RawSignal,
};
