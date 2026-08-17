// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Ecosystem phase catalog (16–890) and v1.1+ advisory engines.

pub mod agentic_platform;
pub mod api_unification;
pub mod autonomous_ops;
pub mod biotech_compute;
pub mod climate_carbon;
pub mod defense_tactical;
pub mod edge_ai_v8;
pub mod edge_registry;
pub mod energy_grid;
pub mod engines;
pub mod finance_trading;
pub mod graphql_engine;
pub mod hyperscale_v7;
pub mod lstm_forecast;
pub mod multicloud_sync;
pub mod opa_validate;
pub mod phase141_190;
pub mod phase191_390;
pub mod phase31_40;
pub mod phase391_690;
pub mod phase41_90;
pub mod phase691_740;
pub mod phase741_790;
pub mod phase791_840;
pub mod phase841_890;
pub mod phase91_140;
pub mod phases;
pub mod platform_meta_v5;
pub mod quantum_edge_v6;
pub mod sovereign_cloud_v3;
pub mod swarm_robotics;
pub mod telco_5g;
pub mod transformer_nlp;
pub mod water_utility;

pub use phases::{PhaseCatalog, PhaseEntry, PhaseStatus};
