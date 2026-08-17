// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Pre-migrate gates for confidential VMs — TEE target match and attestation.

use crate::confidential::attestation::AttestationService;
use crate::confidential::cluster_tee::{node_has_label_true, LABEL_SEV, LABEL_SNP, LABEL_TDX};
use crate::confidential::models::{ConfidentialTee, ConfidentialVmSpec};
use crate::confidential::network::compute_trust_score;
use crate::confidential::policy::TrustPolicy;
use crate::confidential::tee::{probe_host_tee, TeeCapabilities};
use crate::error::{AppError, Result};
use crate::kube::virt;
use k8s_openapi::api::core::v1::Node;
use kube::{Api, Client};

const MIN_TRUST_FOR_MIGRATE: f64 = 0.6;

pub async fn enforce_attested_migration(
    client: &Client,
    namespace: &str,
    vmi_name: &str,
    target_node: Option<&str>,
) -> Result<()> {
    let vm_api: Api<virt::VirtualMachine> = Api::namespaced(client.clone(), namespace);
    let kube_vm = vm_api
        .get(vmi_name)
        .await
        .map_err(|e| AppError::NotFound(format!("VM {namespace}/{vmi_name}: {e}")))?;

    let Some(conf) = crate::confidential::kubevirt::confidential_from_labels(&kube_vm.metadata)
    else {
        return Ok(());
    };
    if !conf.enabled {
        return Ok(());
    }

    let host_tee = TeeCapabilities {
        host: probe_host_tee(),
        clusters: vec![],
        supported_runtime_classes: crate::confidential::tee::supported_runtime_classes(),
    };
    TrustPolicy::from_env().evaluate_vm_create(&conf, &host_tee)?;

    let att = AttestationService::new(crate::confidential::data_dir());
    if conf.attestation.required && !att.passed(vmi_name) {
        return Err(AppError::ValidationError(format!(
            "Confidential migration blocked: attestation not passed for {vmi_name}"
        )));
    }

    let trust = compute_trust_score(
        vmi_name,
        att.passed(vmi_name),
        1,
        conf.isolation.debug_allowed,
        conf.image_digest.as_deref(),
    );
    if trust.composite < MIN_TRUST_FOR_MIGRATE {
        return Err(AppError::ValidationError(format!(
            "Confidential migration blocked: trust score {:.0}% below {:.0}% threshold",
            trust.composite * 100.0,
            MIN_TRUST_FOR_MIGRATE * 100.0
        )));
    }

    if let Some(target) = target_node {
        validate_target_tee(client, target, &conf).await?;
    }

    Ok(())
}

async fn validate_target_tee(
    client: &Client,
    target: &str,
    conf: &ConfidentialVmSpec,
) -> Result<()> {
    let node_api: Api<Node> = Api::all(client.clone());
    let node = node_api
        .get(target)
        .await
        .map_err(|e| AppError::ValidationError(format!("Target node {target} not found: {e}")))?;
    let labels = node.metadata.labels.as_ref();
    let snp = node_has_label_true(labels, LABEL_SNP)
        || node_has_label_true(labels, "kubevirt.io/sev-snp");
    let tdx = node_has_label_true(labels, LABEL_TDX);
    let sev = node_has_label_true(labels, LABEL_SEV);

    let mismatch = match conf.tee {
        ConfidentialTee::Tdx => !tdx,
        ConfidentialTee::SevSnp => !snp,
        ConfidentialTee::Sev | ConfidentialTee::SevEs => !sev && !snp,
    };

    if mismatch {
        return Err(AppError::ValidationError(format!(
            "Confidential migration blocked: target node {target} lacks required TEE ({:?})",
            conf.tee
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_trust_threshold_is_sixty_percent() {
        assert!((MIN_TRUST_FOR_MIGRATE - 0.6).abs() < f64::EPSILON);
    }
}
