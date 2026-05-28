# zyvor.ragnarok Ansible collection

Modules and playbooks for installing and managing the Ragnarok confidential computing platform on Kubernetes.

## Requirements

- `kubectl` configured for the target cluster
- Ansible 2.14+
- Optional: clone of this repository (for manifest paths in playbooks)

## Install collection locally

```bash
cd ansible/collections/ansible_collections/zyvor/ragnarok
ansible-galaxy collection build
ansible-galaxy collection install zyvor-ragnarok-*.tar.gz
```

Or reference the collection path in `ansible.cfg`:

```ini
[defaults]
collections_paths = ./ansible/collections
```

## Modules

| Module | Purpose |
|--------|---------|
| `zyvor.ragnarok.ragnarok_runtime_pool` | Create/update/delete `RuntimePool` CRs |
| `zyvor.ragnarok.ragnarok_instance` | Create/update/delete `RagnarokInstance` CRs |

## Playbook

Install the full confidential fabric (Kata, pools, operator):

```bash
ansible-playbook ansible/playbooks/confidential-fabric.yml \
  -e ragnarok_repo_root="$(pwd)" \
  -e ragnarok_install_gpu=false
```

Verify API after install:

```bash
API_BASE=http://127.0.0.1:30062 ansible-playbook ansible/playbooks/confidential-verify.yml
```

See [docs/guides/MIGRATION-CONFIDENTIAL-FABRIC.md](../../../docs/guides/MIGRATION-CONFIDENTIAL-FABRIC.md) for upgrade paths.
