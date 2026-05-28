# Ansible automation

Ansible playbooks and the `zyvor.ragnarok` collection for confidential platform install and CRD management.

## Quick start

```bash
# From repository root
export ANSIBLE_CONFIG=ansible/ansible.cfg  # optional local config

ansible-playbook ansible/playbooks/confidential-fabric.yml \
  -e ragnarok_repo_root="$(pwd)"

API_BASE=http://127.0.0.1:30062 \
  ansible-playbook ansible/playbooks/confidential-verify.yml \
  -e ragnarok_repo_root="$(pwd)"
```

## Collection modules

See [collections/ansible_collections/zyvor/ragnarok/README.md](collections/ansible_collections/zyvor/ragnarok/README.md).

```yaml
- zyvor.ragnarok.ragnarok_instance:
    name: prod
    namespace: ragnarok
    ingress_host: ragnarok.example.com
    image: ghcr.io/ssahani/ragnarok-backend:0.4.0
    frontend_image: ghcr.io/ssahani/ragnarok-frontend:0.4.0
```

## Related docs

- [docs/guides/MIGRATION-CONFIDENTIAL-FABRIC.md](../docs/guides/MIGRATION-CONFIDENTIAL-FABRIC.md)
- [docs/guides/confidential/PRODUCTION.md](../docs/guides/confidential/PRODUCTION.md)
- [docs/SECURITY-HARDENING.md](../docs/SECURITY-HARDENING.md)
