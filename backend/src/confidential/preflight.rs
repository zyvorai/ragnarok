//! Unified confidential preflight — GuestKit + policy hints for create/migrate.

use super::guestkit::{inspect, GuestKitRequest, InspectionMode};
use super::models::ConfidentialVmSpec;
use super::policy::TrustPolicy;
use super::tee::{probe_host_tee, TeeCapabilities};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreflightRequest {
    pub vm_id: String,
    #[serde(default)]
    pub confidential: Option<ConfidentialVmSpec>,
    pub image_path: Option<String>,
    #[serde(default = "default_mode")]
    pub mode: String,
}

fn default_mode() -> String {
    "pre-launch".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreflightCheck {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreflightResult {
    pub vm_id: String,
    pub ready: bool,
    pub checks: Vec<PreflightCheck>,
    pub guestkit: super::guestkit::GuestKitResult,
}

pub fn run_preflight(req: &PreflightRequest) -> PreflightResult {
    let mode = match req.mode.as_str() {
        "offline-policy" => InspectionMode::OfflinePolicy,
        "post-shutdown" => InspectionMode::PostShutdown,
        "attested-repair" => InspectionMode::AttestedRepair,
        _ => InspectionMode::PreLaunch,
    };

    let guestkit = inspect(&GuestKitRequest {
        vm_id: req.vm_id.clone(),
        image_path: req.image_path.clone(),
        mode,
        policy_manifest: None,
    });

    let mut checks = Vec::new();

    checks.push(PreflightCheck {
        name: "guestkit".into(),
        passed: guestkit.passed,
        detail: guestkit.findings.join("; "),
    });

    if let Some(ref conf) = req.confidential {
        if conf.enabled {
            let host = TeeCapabilities {
                host: probe_host_tee(),
                clusters: vec![],
                supported_runtime_classes: crate::confidential::tee::supported_runtime_classes(),
            };
            let policy_ok = TrustPolicy::from_env()
                .evaluate_vm_create(conf, &host)
                .is_ok();
            checks.push(PreflightCheck {
                name: "trust_policy".into(),
                passed: policy_ok,
                detail: if policy_ok {
                    "Trust policy satisfied".into()
                } else {
                    "Trust policy would reject this spec".into()
                },
            });

            if conf.attestation.required {
                checks.push(PreflightCheck {
                    name: "attestation_required".into(),
                    passed: true,
                    detail: "Attestation required — submit report after VM boot".into(),
                });
            }

            if conf.image_digest.is_none() {
                checks.push(PreflightCheck {
                    name: "signed_image".into(),
                    passed: false,
                    detail: "No launch digest — measured image recommended".into(),
                });
            }
        }
    }

    // hyper2kvm migration preflight stub (Phase 3 preview)
    let hyper2kvm_ok = req.image_path.is_some()
        || std::env::var("RAGNAROK_HYPER2KVM_PREFLIGHT")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
    checks.push(PreflightCheck {
        name: "hyper2kvm".into(),
        passed: hyper2kvm_ok,
        detail: if hyper2kvm_ok {
            "hyper2kvm preflight chain available (image path or RAGNAROK_HYPER2KVM_PREFLIGHT)".into()
        } else {
            "hyper2kvm preflight preview — provide image_path or enable RAGNAROK_HYPER2KVM_PREFLIGHT".into()
        },
    });

    let ready = checks.iter().all(|c| c.passed);

    PreflightResult {
        vm_id: req.vm_id.clone(),
        ready,
        checks,
        guestkit,
    }
}
