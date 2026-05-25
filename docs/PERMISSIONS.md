# Permissions

Fine-grained permissions are enforced by role. Use `GET /api/v1/auth/permissions` after login to list grants for the current user. Admins can view the full matrix at `GET /api/v1/rbac/matrix` and in the UI at `/roles`.

See also [FIVE_TRACK_PLAN.md](./FIVE_TRACK_PLAN.md) for the multi-track roadmap.

| Permission | Admin | Developer | Viewer |
|------------|:-----:|:---------:|:------:|
| vm_read | ✓ | ✓ | ✓ |
| vm_write | ✓ | ✓ | |
| vm_delete | ✓ | | |
| vm_migrate | ✓ | ✓ | |
| gitops_reconcile | ✓ | ✓ | |
| cluster_manage | ✓ | | |
| user_manage | ✓ | | |
| settings_admin | ✓ | | |

Bulk VM delete requires `vm_delete`. Single VM delete remains on the admin route group.
