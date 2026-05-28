#!/usr/bin/python
# Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.

from __future__ import annotations

DOCUMENTATION = r"""
---
module: ragnarok_instance
short_description: Manage RagnarokInstance CRs
description:
  - Creates, updates, or deletes namespaced RagnarokInstance custom resources.
options:
  name:
    description: Instance name (also used for Deployment prefix)
    required: true
    type: str
  namespace:
    description: Target namespace
    default: ragnarok
    type: str
  image:
    description: Backend container image
    type: str
  frontend_image:
    description: Frontend container image
    type: str
  ingress_host:
    description: Ingress hostname
    type: str
  database_url:
    description: PostgreSQL URL (stored in operator-managed Secret)
    type: str
    no_log: true
  jwt_secret:
    description: JWT signing secret (stored in operator-managed Secret)
    type: str
    no_log: true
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
- name: Lab Ragnarok instance
  zyvor.ragnarok.ragnarok_instance:
    name: lab
    namespace: ragnarok
    ingress_host: ragnarok.example.com
    image: ghcr.io/ssahani/ragnarok-backend:0.4.0
    frontend_image: ghcr.io/ssahani/ragnarok-frontend:0.4.0
"""

from ansible.module_utils.basic import AnsibleModule

from ..module_utils.k8s_cr import kubectl_apply, kubectl_delete


def build_manifest(params: dict) -> dict:
    spec: dict = {}
    for key, field in (
        ("image", "image"),
        ("frontend_image", "frontendImage"),
        ("ingress_host", "ingressHost"),
        ("database_url", "databaseUrl"),
        ("jwt_secret", "jwtSecret"),
    ):
        if params.get(key):
            spec[field] = params[key]

    return {
        "apiVersion": "ragnarok.io/v1alpha1",
        "kind": "RagnarokInstance",
        "metadata": {
            "name": params["name"],
            "namespace": params["namespace"],
        },
        "spec": spec,
    }


def run_module() -> None:
    module = AnsibleModule(
        argument_spec={
            "name": {"required": True, "type": "str"},
            "namespace": {"type": "str", "default": "ragnarok"},
            "image": {"type": "str"},
            "frontend_image": {"type": "str"},
            "ingress_host": {"type": "str"},
            "database_url": {"type": "str", "no_log": True},
            "jwt_secret": {"type": "str", "no_log": True},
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
            "ragnarokinstance",
            params["name"],
            kubeconfig,
            namespace=params["namespace"],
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
