// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Background worker: update per-VM metric baselines (leader-elected).

use crate::intelligence::store::BaselineStore;
use crate::namespace_scope::NamespaceScope;
use crate::services::leader_election::LeaderElector;
use crate::AppState;
use std::time::Duration;

pub async fn run_baseline_worker(state: AppState, leader: LeaderElector) {
    let mut interval = tokio::time::interval(Duration::from_secs(3600));
    loop {
        interval.tick().await;
        if !leader.is_leader().await {
            continue;
        }
        if let Err(e) = tick(&state).await {
            tracing::warn!("Baseline worker tick failed: {}", e);
        }
    }
}

async fn tick(state: &AppState) -> crate::error::Result<()> {
    let scope = NamespaceScope::ClusterWide;
    let vms = state.vm_service.list_vms_with_scope(None, scope).await?;
    for vm in vms.iter().take(200) {
        let ns = if vm.namespace.is_empty() {
            state.config.default_namespace.as_str()
        } else {
            vm.namespace.as_str()
        };
        let vm_id = format!("{}/{}", ns, vm.name);
        let _ =
            BaselineStore::update_vm_baselines(&state.db, &state.metrics_service, &vm_id, &vm.name)
                .await;
    }
    tracing::debug!(
        "Baseline worker updated {} VM baselines",
        vms.len().min(200)
    );
    Ok(())
}
