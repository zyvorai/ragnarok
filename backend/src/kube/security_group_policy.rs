// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

//! Pure functions turning a VM's attached [`SecurityGroup`]s into the Kubernetes objects that
//! actually enforce them: a plain `NetworkPolicy` (always) and, best-effort, a
//! `CiliumNetworkPolicy` (only if the Cilium CRD is present in the cluster -- see
//! `routes::security_groups` for the create-or-continue-on-404 caller). No I/O here, so these
//! are unit-testable without a cluster.

use std::collections::BTreeMap;

use k8s_openapi::api::networking::v1::{
    IPBlock, NetworkPolicy, NetworkPolicyEgressRule, NetworkPolicyIngressRule, NetworkPolicyPeer,
    NetworkPolicyPort, NetworkPolicySpec,
};
use k8s_openapi::apimachinery::pkg::apis::meta::v1::{LabelSelector, ObjectMeta, OwnerReference};
use k8s_openapi::apimachinery::pkg::util::intstr::IntOrString;
use serde_json::{json, Value};

use crate::services::security_group_service::{Direction, Protocol, SecurityGroup, SecurityGroupRule};

/// The generated NetworkPolicy/CiliumNetworkPolicy for a VM share this name -- one derived
/// artifact per VM, rebuilt in full on every attach/detach/edit rather than incrementally
/// patched, so DB state and cluster state can never drift apart.
pub fn policy_name(vm_name: &str) -> String {
    format!("sg-{vm_name}")
}

fn owner_reference(vm_name: &str, vm_uid: &str) -> OwnerReference {
    OwnerReference {
        api_version: "kubevirt.io/v1".to_string(),
        kind: "VirtualMachine".to_string(),
        name: vm_name.to_string(),
        uid: vm_uid.to_string(),
        controller: Some(true),
        block_owner_deletion: Some(true),
    }
}

fn labels(vm_name: &str) -> BTreeMap<String, String> {
    BTreeMap::from([
        ("managed-by".to_string(), "ragnarok".to_string()),
        ("ragnarok.zyvor.dev/vm".to_string(), vm_name.to_string()),
    ])
}

fn protocol_str(p: Protocol) -> Option<&'static str> {
    match p {
        Protocol::Tcp => Some("TCP"),
        Protocol::Udp => Some("UDP"),
        // Plain NetworkPolicy has no ICMP-specific `protocol` value and `All` means "don't
        // restrict by port at all" -- both fall through to `ports: None` (unrestricted ports)
        // at the call site, which is the closest honest representation available here.
        Protocol::Icmp | Protocol::All => None,
    }
}

fn build_ports(rule: &SecurityGroupRule) -> Option<Vec<NetworkPolicyPort>> {
    let protocol = protocol_str(rule.protocol)?;
    let min = rule.port_min?;
    let mut port = NetworkPolicyPort {
        protocol: Some(protocol.to_string()),
        port: Some(IntOrString::Int(min as i32)),
        end_port: None,
    };
    if let Some(max) = rule.port_max {
        if max > min {
            port.end_port = Some(max as i32);
        }
    }
    Some(vec![port])
}

/// Builds the full-replace `NetworkPolicy` for a VM from its currently-attached security
/// groups. Returns `None` when `groups` is empty -- a VM with no attached groups gets **no**
/// generated policy at all, preserving today's zero-enforcement default exactly (see
/// `k8s/base/network-policies.yaml`, which already excludes `virt-launcher` pods from
/// default-deny).
pub fn build_network_policy(
    vm_name: &str,
    namespace: &str,
    vm_uid: &str,
    groups: &[SecurityGroup],
) -> Option<NetworkPolicy> {
    if groups.is_empty() {
        return None;
    }

    let mut ingress: Vec<NetworkPolicyIngressRule> = Vec::new();
    let mut egress: Vec<NetworkPolicyEgressRule> = Vec::new();

    for group in groups {
        for rule in &group.rules {
            let peer = NetworkPolicyPeer {
                ip_block: Some(IPBlock {
                    cidr: rule.cidr.clone(),
                    except: None,
                }),
                ..Default::default()
            };
            let ports = build_ports(rule);
            match rule.direction {
                Direction::Ingress => ingress.push(NetworkPolicyIngressRule {
                    from: Some(vec![peer]),
                    ports,
                }),
                Direction::Egress => egress.push(NetworkPolicyEgressRule {
                    to: Some(vec![peer]),
                    ports,
                }),
            }
        }
    }

    // An empty `ingress`/`egress` list *with* that direction in `policyTypes` means "deny
    // all" for that direction, which is different from "no policy" -- only include a
    // direction in policyTypes (and thus enforce it) when at least one rule produced it.
    let mut policy_types = Vec::new();
    if !ingress.is_empty() {
        policy_types.push("Ingress".to_string());
    }
    if !egress.is_empty() {
        policy_types.push("Egress".to_string());
    }

    Some(NetworkPolicy {
        metadata: ObjectMeta {
            name: Some(policy_name(vm_name)),
            namespace: Some(namespace.to_string()),
            labels: Some(labels(vm_name)),
            owner_references: Some(vec![owner_reference(vm_name, vm_uid)]),
            ..Default::default()
        },
        spec: Some(NetworkPolicySpec {
            pod_selector: Some(LabelSelector {
                match_labels: Some(BTreeMap::from([(
                    "kubevirt.io/domain".to_string(),
                    vm_name.to_string(),
                )])),
                ..Default::default()
            }),
            ingress: if ingress.is_empty() { None } else { Some(ingress) },
            egress: if egress.is_empty() { None } else { Some(egress) },
            policy_types: if policy_types.is_empty() { None } else { Some(policy_types) },
        }),
    })
}

/// Builds the best-effort `CiliumNetworkPolicy` equivalent (untyped JSON, since the Cilium
/// CRD isn't vendored here -- mirrors `routes::network_policies`'s existing dynamic-object
/// handling for Cilium). `None` when `groups` is empty, same rationale as the plain policy.
pub fn build_cilium_network_policy(
    vm_name: &str,
    namespace: &str,
    vm_uid: &str,
    groups: &[SecurityGroup],
) -> Option<Value> {
    if groups.is_empty() {
        return None;
    }

    let mut ingress: Vec<Value> = Vec::new();
    let mut egress: Vec<Value> = Vec::new();

    for group in groups {
        for rule in &group.rules {
            let to_ports = cilium_to_ports(rule);
            match rule.direction {
                Direction::Ingress => {
                    let mut entry = json!({ "fromCIDR": [rule.cidr] });
                    if let Some(tp) = to_ports {
                        entry["toPorts"] = tp;
                    }
                    ingress.push(entry);
                }
                Direction::Egress => {
                    let mut entry = json!({ "toCIDR": [rule.cidr] });
                    if let Some(tp) = to_ports {
                        entry["toPorts"] = tp;
                    }
                    egress.push(entry);
                }
            }
        }
    }

    Some(json!({
        "apiVersion": "cilium.io/v2",
        "kind": "CiliumNetworkPolicy",
        "metadata": {
            "name": policy_name(vm_name),
            "namespace": namespace,
            "labels": labels(vm_name),
            "ownerReferences": [{
                "apiVersion": "kubevirt.io/v1",
                "kind": "VirtualMachine",
                "name": vm_name,
                "uid": vm_uid,
                "controller": true,
                "blockOwnerDeletion": true,
            }],
        },
        "spec": {
            "endpointSelector": { "matchLabels": { "kubevirt.io/domain": vm_name } },
            "ingress": ingress,
            "egress": egress,
        },
    }))
}

fn cilium_to_ports(rule: &SecurityGroupRule) -> Option<Value> {
    let protocol = protocol_str(rule.protocol)?;
    let min = rule.port_min?;
    let mut port = json!({ "port": min.to_string(), "protocol": protocol });
    if let Some(max) = rule.port_max {
        if max > min {
            port["endPort"] = json!(max);
        }
    }
    Some(json!([{ "ports": [port] }]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::security_group_service::SecurityGroupRule;
    use chrono::Utc;

    fn group_with_rules(rules: Vec<SecurityGroupRule>) -> SecurityGroup {
        SecurityGroup {
            id: "sg-1".to_string(),
            name: "web".to_string(),
            namespace: "ragnarok-vms".to_string(),
            description: String::new(),
            created_by: "test".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            rules,
        }
    }

    fn ssh_rule() -> SecurityGroupRule {
        SecurityGroupRule {
            id: "r1".to_string(),
            direction: Direction::Ingress,
            protocol: Protocol::Tcp,
            port_min: Some(22),
            port_max: Some(22),
            cidr: "0.0.0.0/0".to_string(),
            description: String::new(),
        }
    }

    #[test]
    fn no_groups_yields_no_policy() {
        assert!(build_network_policy("web01", "ns", "uid-1", &[]).is_none());
        assert!(build_cilium_network_policy("web01", "ns", "uid-1", &[]).is_none());
    }

    #[test]
    fn ingress_only_rule_omits_egress_from_policy_types() {
        let groups = vec![group_with_rules(vec![ssh_rule()])];
        let np = build_network_policy("web01", "ns", "uid-1", &groups).unwrap();
        let spec = np.spec.unwrap();
        assert_eq!(spec.policy_types.unwrap(), vec!["Ingress".to_string()]);
        assert!(spec.ingress.is_some());
        assert!(spec.egress.is_none());
    }

    #[test]
    fn port_range_sets_end_port_only_when_greater() {
        let mut rule = ssh_rule();
        rule.port_min = Some(8000);
        rule.port_max = Some(8100);
        let ports = build_ports(&rule).unwrap();
        assert_eq!(ports[0].port, Some(IntOrString::Int(8000)));
        assert_eq!(ports[0].end_port, Some(8100));
    }

    #[test]
    fn owner_reference_points_at_the_vm() {
        let groups = vec![group_with_rules(vec![ssh_rule()])];
        let np = build_network_policy("web01", "ns", "uid-123", &groups).unwrap();
        let owner = &np.metadata.owner_references.unwrap()[0];
        assert_eq!(owner.name, "web01");
        assert_eq!(owner.uid, "uid-123");
        assert_eq!(owner.kind, "VirtualMachine");
    }

    #[test]
    fn cilium_policy_uses_string_ports() {
        let groups = vec![group_with_rules(vec![ssh_rule()])];
        let cnp = build_cilium_network_policy("web01", "ns", "uid-1", &groups).unwrap();
        let port = &cnp["spec"]["ingress"][0]["toPorts"][0]["ports"][0]["port"];
        assert_eq!(port.as_str(), Some("22"));
    }
}
