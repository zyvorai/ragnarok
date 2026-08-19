// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Apply security profile / runtime pool to CreateVmRequest.

use crate::confidential::runtime_pool::{
    apply_runtime_labels, find_pool, list_runtime_pools, pool_for_profile,
};
use crate::confidential::security_profile::{resolve_profile, SecurityProfileId};
use crate::error::{AppError, Result};
use crate::models::CreateVmRequest;
use kube::Client;

pub async fn apply_security_profile_to_vm_request(
    client: Option<Client>,
    mut req: CreateVmRequest,
) -> Result<CreateVmRequest> {
    let pool_ref = req.runtime_pool_ref.clone();
    let profile = req.security_profile.clone();

    if pool_ref.is_none() && profile.is_none() {
        return Ok(req);
    }

    let pools = list_runtime_pools(client).await;
    let pool = if let Some(ref name) = pool_ref {
        find_pool(&pools, name)
            .ok_or_else(|| AppError::ValidationError(format!("Unknown runtime pool '{name}'")))?
    } else if let Some(ref p) = profile {
        pool_for_profile(&pools, p).ok_or_else(|| {
            AppError::ValidationError(format!("No runtime pool for profile '{p}'"))
        })?
    } else {
        return Ok(req);
    };

    let profile_name = profile
        .as_deref()
        .or_else(|| pool.security_profiles.first().map(|s| s.as_str()))
        .unwrap_or("standard-confidential");

    if let Some(resolved) = resolve_profile(profile_name, pool) {
        if req.confidential.is_none()
            || !req
                .confidential
                .as_ref()
                .map(|c| c.enabled)
                .unwrap_or(false)
        {
            req.confidential = Some(resolved.confidential);
        }
        req.runtime_pool_ref = Some(resolved.runtime_pool_ref);
        req.security_profile = Some(resolved.profile);
    } else if SecurityProfileId::parse(profile_name).is_none() {
        return Err(AppError::ValidationError(format!(
            "Unknown security profile '{profile_name}'"
        )));
    }

    let mut merged = serde_json::Map::new();
    if let Some(obj) = req.labels.as_ref().and_then(|v| v.as_object()) {
        for (k, v) in obj {
            merged.insert(k.clone(), v.clone());
        }
    }
    apply_runtime_labels(&mut merged, pool, profile_name);
    req.labels = Some(serde_json::Value::Object(merged));

    crate::confidential::sovereign::enforce_pool_region(pool).map_err(AppError::ValidationError)?;

    Ok(req)
}

pub fn fabric_readiness(
    composite_ok: bool,
    spire_enabled: bool,
    spire_agent: bool,
    pool_count: usize,
    pool_ready: usize,
    probes: &crate::confidential::fabric_probes::FabricProbeResult,
) -> serde_json::Value {
    let rc_ready = probes.runtime_classes.iter().filter(|r| r.present).count();
    serde_json::json!({
        "coco": {
            "status": probes.coco.status,
            "namespaceExists": probes.coco.namespace_exists,
            "hint": probes.coco.hint
        },
        "spire": {
            "enabled": spire_enabled,
            "agentReachable": spire_agent,
            "status": if spire_enabled && spire_agent { "ready" } else if spire_enabled { "degraded" } else { "optional" }
        },
        "aether": { "compositeLinked": composite_ok },
        "runtimePools": {
            "total": pool_count,
            "ready": pool_ready,
            "status": if pool_ready > 0 { "ready" } else { "no_capacity" }
        },
        "runtimeClasses": {
            "probed": probes.runtime_classes,
            "ready": rc_ready,
            "status": if rc_ready > 0 { "ready" } else { "not_installed" }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::confidential::fabric_probes::{CocoProbe, FabricProbeResult, RuntimeClassProbe};

    fn probes(rc_present: bool) -> crate::confidential::fabric_probes::FabricProbeResult {
        FabricProbeResult {
            coco: CocoProbe {
                status: "ready".into(),
                namespace_exists: true,
                hint: "".into(),
            },
            runtime_classes: vec![RuntimeClassProbe {
                name: "kata-clh-snp".into(),
                present: rc_present,
                handler: Some("kata-qemu-snp".into()),
            }],
        }
    }

    #[test]
    fn ready_when_pools_and_runtime_classes_present() {
        let result = fabric_readiness(true, true, true, 2, 1, &probes(true));
        assert_eq!(result["runtimePools"]["status"], "ready");
        assert_eq!(result["runtimeClasses"]["status"], "ready");
        assert_eq!(result["spire"]["status"], "ready");
    }

    #[test]
    fn no_capacity_and_not_installed_when_nothing_ready() {
        let result = fabric_readiness(false, false, false, 0, 0, &probes(false));
        assert_eq!(result["runtimePools"]["status"], "no_capacity");
        assert_eq!(result["runtimeClasses"]["status"], "not_installed");
        assert_eq!(result["spire"]["status"], "optional");
        assert_eq!(result["aether"]["compositeLinked"], false);
    }

    #[test]
    fn spire_degraded_when_enabled_but_agent_unreachable() {
        let result = fabric_readiness(true, true, false, 1, 1, &probes(true));
        assert_eq!(result["spire"]["status"], "degraded");
    }
}
