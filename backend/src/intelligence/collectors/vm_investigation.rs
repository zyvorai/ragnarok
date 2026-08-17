// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Collect investigation signals for a VM scope.

use crate::intelligence::types::{EvidenceRef, RawSignal};
use crate::services::root_cause_service::RootCauseService;
use crate::AppState;

pub async fn collect_vm_signals(
    state: &AppState,
    cluster_id: Option<&str>,
    namespace: &str,
    vm_name: &str,
) -> (
    Vec<RawSignal>,
    Vec<crate::intelligence::types::InvestigationStep>,
) {
    let mut signals = Vec::new();
    let mut trace = Vec::new();
    let t0 = std::time::Instant::now();

    // Root cause analysis
    let rca = RootCauseService::new(state.cluster_manager.clone());
    match rca
        .analyze(cluster_id, namespace, vm_name, &state.event_service)
        .await
    {
        Ok(analysis) => {
            if let Some(ref cause) = analysis.root_cause {
                signals.push(RawSignal {
                    cause: cause.clone(),
                    confidence: analysis.confidence,
                    evidence: vec![EvidenceRef {
                        kind: "root_cause".to_string(),
                        label: "Root cause analysis".to_string(),
                        detail: serde_json::json!({ "summary": analysis.summary }),
                    }],
                    source: "root_cause_service".to_string(),
                });
            }
            for rec in &analysis.recommendations {
                signals.push(RawSignal {
                    cause: rec.clone(),
                    confidence: 0.6,
                    evidence: vec![],
                    source: "root_cause_recommendation".to_string(),
                });
            }
            trace.push(step_ok(
                "root_cause",
                &format!("RCA confidence {:.0}%", analysis.confidence * 100.0),
                t0.elapsed().as_millis(),
            ));
        }
        Err(e) => {
            trace.push(step_fail(
                "root_cause",
                &e.to_string(),
                t0.elapsed().as_millis(),
            ));
        }
    }

    // VM metrics
    let t1 = std::time::Instant::now();
    match state.metrics_service.get_vm_metrics(vm_name).await {
        Ok(m) => {
            if m.cpu_usage_percent > 85.0 {
                signals.push(RawSignal {
                    cause: format!("High CPU usage ({:.0}%)", m.cpu_usage_percent),
                    confidence: 0.75,
                    evidence: vec![EvidenceRef {
                        kind: "metrics".to_string(),
                        label: "CPU".to_string(),
                        detail: serde_json::json!({ "cpu_percent": m.cpu_usage_percent }),
                    }],
                    source: "prometheus".to_string(),
                });
            }
            let mem_pct = if m.memory_total_bytes > 0 {
                (m.memory_usage_bytes as f64 / m.memory_total_bytes as f64) * 100.0
            } else {
                0.0
            };
            if mem_pct > 90.0 {
                signals.push(RawSignal {
                    cause: format!("High memory usage ({:.0}%)", mem_pct),
                    confidence: 0.8,
                    evidence: vec![EvidenceRef {
                        kind: "metrics".to_string(),
                        label: "Memory".to_string(),
                        detail: serde_json::json!({ "memory_percent": mem_pct }),
                    }],
                    source: "prometheus".to_string(),
                });
            }
            trace.push(step_ok(
                "vm_metrics",
                "Collected VM metrics",
                t1.elapsed().as_millis(),
            ));
        }
        Err(e) => {
            trace.push(step_fail(
                "vm_metrics",
                &e.to_string(),
                t1.elapsed().as_millis(),
            ));
        }
    }

    // Recent migrations
    let t2 = std::time::Instant::now();
    let scope = crate::namespace_scope::NamespaceScope::Namespaces(vec![namespace.to_string()]);
    if let Ok(migrations) = state
        .migration_service
        .list_migrations(cluster_id, scope)
        .await
    {
        let recent: Vec<_> = migrations
            .iter()
            .filter(|m| m.vmi_name == vm_name)
            .take(5)
            .collect();
        if !recent.is_empty() {
            signals.push(RawSignal {
                cause: format!("Recent migration activity ({} in scope)", recent.len()),
                confidence: 0.55,
                evidence: vec![EvidenceRef {
                    kind: "migration".to_string(),
                    label: "Migration history".to_string(),
                    detail: serde_json::to_value(&recent).unwrap_or_default(),
                }],
                source: "migration_service".to_string(),
            });
        }
        trace.push(step_ok(
            "migrations",
            &format!("Found {} migration(s) for VM", recent.len()),
            t2.elapsed().as_millis(),
        ));
    } else {
        trace.push(step_fail(
            "migrations",
            "Failed to list migrations",
            t2.elapsed().as_millis(),
        ));
    }

    // Cluster pressure
    let t3 = std::time::Instant::now();
    if let Ok(cluster) = state.metrics_service.get_cluster_metrics().await {
        if cluster.cpu_usage_percent > 80.0 {
            signals.push(RawSignal {
                cause: format!(
                    "Cluster CPU pressure ({:.0}% used)",
                    cluster.cpu_usage_percent
                ),
                confidence: 0.65,
                evidence: vec![EvidenceRef {
                    kind: "cluster".to_string(),
                    label: "Cluster metrics".to_string(),
                    detail: serde_json::json!({
                        "cpu_usage_percent": cluster.cpu_usage_percent,
                        "memory_usage_percent": cluster.memory_usage_percent,
                    }),
                }],
                source: "cluster_metrics".to_string(),
            });
        }
        trace.push(step_ok(
            "cluster_metrics",
            "Cluster metrics collected",
            t3.elapsed().as_millis(),
        ));
    }

    // Confidential attestation / trust signals
    let t4 = std::time::Instant::now();
    if let Ok(client) = state.cluster_manager.get_client(cluster_id).await {
        let vm_api: kube::Api<crate::kube::virt::VirtualMachine> =
            kube::Api::namespaced(client, namespace);
        if let Ok(kube_vm) = vm_api.get(vm_name).await {
            if let Some(conf) =
                crate::confidential::kubevirt::confidential_from_labels(&kube_vm.metadata)
            {
                if conf.enabled {
                    let att = crate::confidential::attestation::AttestationService::new(
                        crate::confidential::data_dir(),
                    );
                    let passed = att.passed(vm_name);
                    let trust = crate::confidential::network::compute_trust_score(
                        vm_name,
                        passed,
                        1,
                        conf.isolation.debug_allowed,
                        conf.image_digest.as_deref(),
                    );
                    if !passed && conf.attestation.required {
                        signals.push(RawSignal {
                            cause: "Confidential VM attestation not passed".to_string(),
                            confidence: 0.85,
                            evidence: vec![EvidenceRef {
                                kind: "confidential".to_string(),
                                label: "Attestation".to_string(),
                                detail: serde_json::json!({
                                    "tee": format!("{:?}", conf.tee),
                                    "required": conf.attestation.required,
                                }),
                            }],
                            source: "attestation_service".to_string(),
                        });
                    }
                    if trust.composite < 0.6 {
                        signals.push(RawSignal {
                            cause: format!(
                                "Low confidential trust score ({:.0}%)",
                                trust.composite * 100.0
                            ),
                            confidence: 0.7,
                            evidence: vec![EvidenceRef {
                                kind: "confidential".to_string(),
                                label: "Trust composite".to_string(),
                                detail: serde_json::json!(trust),
                            }],
                            source: "trust_score".to_string(),
                        });
                    }
                    trace.push(step_ok(
                        "confidential_trust",
                        &format!("Trust {:.0}%", trust.composite * 100.0),
                        t4.elapsed().as_millis(),
                    ));
                }
            }
        } else {
            trace.push(step_fail(
                "confidential_trust",
                "VM not found",
                t4.elapsed().as_millis(),
            ));
        }
    }

    (signals, trace)
}

fn step_ok(step: &str, summary: &str, ms: u128) -> crate::intelligence::types::InvestigationStep {
    crate::intelligence::types::InvestigationStep {
        step: step.to_string(),
        status: "ok".to_string(),
        summary: summary.to_string(),
        duration_ms: Some(ms as u64),
    }
}

fn step_fail(step: &str, summary: &str, ms: u128) -> crate::intelligence::types::InvestigationStep {
    crate::intelligence::types::InvestigationStep {
        step: step.to_string(),
        status: "failed".to_string(),
        summary: summary.to_string(),
        duration_ms: Some(ms as u64),
    }
}
