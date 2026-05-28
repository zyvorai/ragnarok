#!/usr/bin/python
# Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

from __future__ import annotations

DOCUMENTATION = r"""
---
module: ragnarok_runtime_pool
short_description: Manage Ragnarok RuntimePool CRs
description:
  - Creates, updates, or deletes cluster-scoped RuntimePool custom resources.
options:
  name:
    description: RuntimePool metadata.name
    required: true
    type: str
  tee:
    description: TEE type (sev-snp, sev-es, sev, tdx)
    required: true
    type: str
  runtime_class:
    description: Kubernetes RuntimeClass name
    required: true
    type: str
  display_name:
    description: Human-readable pool name
    type: str
  gpu:
    description: GPU confidential pool
    type: bool
    default: false
  node_selector:
    description: Node label selector map
    type: dict
  state:
    description: Desired CR presence
    choices: [present, absent]
    default: present
    type: str
  kubeconfig:
    description: Path to kubeconfig
    type: str
author:
  - ZyvorAI Labs
"""

EXAMPLES = r"""
- name: Standard SEV-SNP pool
  zyvor.ragnarok.ragnarok_runtime_pool:
    name: pool-standard-confidential-snp
    tee: sev-snp
    runtime_class: kata-clh-snp
    display_name: Standard confidential (SEV-SNP)
    node_selector:
      node.kubernetes.io/sev-snp: "true"
"""

RETURN = r"""
changed:
  description: Whether the cluster object changed
  type: bool
"""

from ansible.module_utils.basic import AnsibleModule

from ..module_utils.k8s_cr import kubectl_apply, kubectl_delete


def build_manifest(params: dict) -> dict:
    spec: dict = {
        "tee": params["tee"],
        "runtimeClass": params["runtime_class"],
        "gpu": params["gpu"],
    }
    if params.get("display_name"):
        spec["displayName"] = params["display_name"]
    if params.get("node_selector"):
        spec["nodeSelector"] = params["node_selector"]

    return {
        "apiVersion": "ragnarok.io/v1alpha1",
        "kind": "RuntimePool",
        "metadata": {"name": params["name"]},
        "spec": spec,
    }


def run_module() -> None:
    module = AnsibleModule(
        argument_spec={
            "name": {"required": True, "type": "str"},
            "tee": {"required": True, "type": "str"},
            "runtime_class": {"required": True, "type": "str"},
            "display_name": {"type": "str"},
            "gpu": {"type": "bool", "default": False},
            "node_selector": {"type": "dict"},
            "state": {"type": "str", "default": "present", "choices": ["present", "absent"]},
            "kubeconfig": {"type": "str"},
        },
        supports_check_mode=True,
    )

    params = module.params
    kubeconfig = params.get("kubeconfig")

    if params["state"] == "absent":
        if module.check_mode:
            module.exit_json(changed=True)
        rc, out, err = kubectl_delete(
            "runtimepool",
            params["name"],
            kubeconfig,
        )
        if rc != 0:
            module.fail_json(msg=err or out, rc=rc)
        module.exit_json(changed=True, stdout=out)

    manifest = build_manifest(params)
    if module.check_mode:
        module.exit_json(changed=True, manifest=manifest)

    rc, out, err = kubectl_apply(manifest, kubeconfig)
    if rc != 0:
        module.fail_json(msg=err or out, rc=rc)
    module.exit_json(changed=True, stdout=out, manifest=manifest)


if __name__ == "__main__":
    run_module()
