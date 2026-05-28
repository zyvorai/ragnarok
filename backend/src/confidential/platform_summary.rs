// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Single-pane confidential platform health rollup (Phase 11).

use kube::Client;
use serde::{Deserialize, Serialize};

use super::apply_profile::fabric_readiness;
use super::runtime_pool::list_runtime_pools;
use super::sovereign::sovereign_status;
use super::spire;
use crate::db::DbPool;
use crate::error::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformSummary {
    pub phase: String,
    pub pools_total: u32,
    pub pools_ready: u32,
    pub trust_domains: u32,
    pub audit_events: u64,
    pub spire_ready: bool,
    pub sovereign_active: bool,
    pub fabric_status: String,
    pub composite_linked: bool,
    pub notes: Vec<String>,
}

pub async fn build_platform_summary(
    db: &DbPool,
    client: Option<Client>,
    composite_linked: bool,
) -> Result<PlatformSummary> {
    let pools = list_runtime_pools(client.clone()).await;
    let pools_total = pools.len() as u32;
    let pools_ready = pools
        .iter()
        .filter(|p| p.status.phase == "Ready")
        .count() as u32;

    let domains = super::governance::list_trust_domains(db).await?;
    let audit_events = super::governance::count_audit(db).await? as u64;

    let spire = spire::status();
    let sovereign = sovereign_status();
    let probes = super::fabric_probes::probe_cluster(client.as_ref()).await;
    let fabric = fabric_readiness(
        composite_linked,
        spire.enabled,
        spire.agent_reachable,
        pools.len(),
        pools_ready as usize,
        &probes,
    );

    let fabric_status = fabric
        .get("runtimePools")
        .and_then(|v| v.get("status"))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();

    let mut notes = Vec::new();
    if pools_ready == 0 {
        notes.push("No runtime pools in Ready phase".into());
    }
    if spire.enabled && !spire.agent_reachable {
        notes.push("SPIRE enabled but agent unreachable".into());
    }
    if sovereign.config.region_lock.is_some() {
        notes.push("Sovereign region lock active".into());
    }

    let phase = if pools_ready > 0 && (!spire.enabled || spire.agent_reachable) {
        "Operational"
    } else if pools_ready > 0 {
        "Degraded"
    } else {
        "NoCapacity"
    };

    Ok(PlatformSummary {
        phase: phase.into(),
        pools_total,
        pools_ready,
        trust_domains: domains.len() as u32,
        audit_events,
        spire_ready: spire.enabled && spire.agent_reachable,
        sovereign_active: sovereign.air_gap_active || sovereign.region_enforcement,
        fabric_status,
        composite_linked,
        notes,
    })
}
