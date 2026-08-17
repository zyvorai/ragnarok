// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Apply confidential settings to KubeVirt VirtualMachine CRs.

use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use serde_json::json;

use super::models::{AttestationPolicy, ConfidentialTee, ConfidentialVmSpec};
use crate::kube::virt;

pub fn apply_confidential_vm(
    vm: &mut virt::VirtualMachine,
    conf: &ConfidentialVmSpec,
    vm_name: &str,
) {
    if !conf.enabled {
        return;
    }

    let domain = &mut vm.spec.template.spec.domain;

    domain.launch_security = Some(build_launch_security(conf));

    if conf.isolation.vtpm {
        domain.devices.tpm = Some(json!({}));
    }

    if conf.attestation.policy == AttestationPolicy::Strict || !conf.isolation.debug_allowed {
        let firmware_uuid = firmware_uuid_for_vm(vm_name);
        domain.firmware = Some(json!({
            "bootloader": { "efi": { "secureBoot": false } },
            "uuid": firmware_uuid
        }));
        domain.features = Some(json!({
            "smm": { "enabled": true }
        }));
    }

    let mut node_sel = super::tee::tee_node_selector(conf.tee);
    if let Some(existing) = vm.spec.template.spec.node_selector.take() {
        node_sel.extend(existing);
    }
    if !node_sel.is_empty() {
        vm.spec.template.spec.node_selector = Some(node_sel);
    }

    let mut labels = vm.metadata.labels.take().unwrap_or_default();
    labels.insert("ragnarok.zyvor.dev/confidential".into(), "true".into());
    labels.insert(
        "ragnarok.zyvor.dev/tee".into(),
        serde_json::to_string(&conf.tee)
            .unwrap_or_else(|_| "sev-snp".into())
            .trim_matches('"')
            .to_string(),
    );
    vm.metadata.labels = Some(labels);

    if let Some(digest) = &conf.image_digest {
        let mut ann = vm.metadata.annotations.take().unwrap_or_default();
        ann.insert("ragnarok.zyvor.dev/launch-digest".into(), digest.clone());
        vm.metadata.annotations = Some(ann);
    }
}

/// KubeVirt/libvirt require a RFC-4122 UUID in firmware.sysinfo (not the VM name).
fn firmware_uuid_for_vm(vm_name: &str) -> String {
    uuid::Uuid::new_v5(
        &uuid::Uuid::NAMESPACE_DNS,
        format!("ragnarok.zyvor.dev/vm/{vm_name}").as_bytes(),
    )
    .to_string()
}

fn build_launch_security(conf: &ConfidentialVmSpec) -> serde_json::Value {
    match conf.tee {
        ConfidentialTee::Sev | ConfidentialTee::SevEs | ConfidentialTee::SevSnp => json!({
            "sev": {
                "policy": {
                    "encryptedState": conf.isolation.encrypted_state,
                    "debug": conf.isolation.debug_allowed,
                    "keySharing": false
                }
            }
        }),
        ConfidentialTee::Tdx => json!({ "tdx": {} }),
    }
}

pub fn confidential_from_labels(meta: &ObjectMeta) -> Option<ConfidentialVmSpec> {
    let labels = meta.labels.as_ref()?;
    if labels.get("ragnarok.zyvor.dev/confidential") != Some(&"true".to_string()) {
        return None;
    }
    let tee = labels
        .get("ragnarok.zyvor.dev/tee")
        .and_then(|t| match t.as_str() {
            "sev-snp" => Some(ConfidentialTee::SevSnp),
            "sev-es" => Some(ConfidentialTee::SevEs),
            "sev" => Some(ConfidentialTee::Sev),
            "tdx" => Some(ConfidentialTee::Tdx),
            _ => None,
        })
        .unwrap_or(ConfidentialTee::SevSnp);
    Some(ConfidentialVmSpec {
        enabled: true,
        tee,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;

    #[test]
    fn apply_sets_launch_security() {
        let mut vm = virt::VirtualMachine {
            api_version: "kubevirt.io/v1".into(),
            kind: "VirtualMachine".into(),
            metadata: ObjectMeta::default(),
            spec: virt::VirtualMachineSpec {
                running: Some(true),
                template: virt::VirtualMachineTemplate {
                    metadata: None,
                    spec: virt::VirtualMachineInstanceSpec {
                        domain: virt::DomainSpec::default(),
                        volumes: None,
                        networks: None,
                        node_selector: None,
                    },
                },
            },
            status: None,
        };
        let conf = ConfidentialVmSpec {
            enabled: true,
            tee: ConfidentialTee::SevSnp,
            attestation: super::super::models::ConfidentialAttestationSpec {
                required: true,
                policy: AttestationPolicy::Strict,
            },
            isolation: super::super::models::ConfidentialIsolationSpec {
                vtpm: true,
                encrypted_state: true,
                debug_allowed: false,
            },
            ..Default::default()
        };
        apply_confidential_vm(&mut vm, &conf, "test-vm");
        assert!(vm.spec.template.spec.domain.launch_security.is_some());
        assert!(vm.spec.template.spec.domain.devices.tpm.is_some());
    }
}
