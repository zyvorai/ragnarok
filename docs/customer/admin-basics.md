# Admin Basics (Ragnarok)

## Ports / access

| Port | Service |
|------|--------|
| **5010** | Backend API (in-cluster / Helm) |
| **30061** | Frontend UI NodePort (typical remote k3s deploy) |
| **30062** | Backend API NodePort (typical remote k3s deploy) |

Confirm with `kubectl -n ragnarok get svc` after install.

## Auth

| Mode | Detail |
|------|--------|
| **Evaluation token** | Signed `trial.token` (Ed25519 JWT) beside the binary, or `RAGNAROK_TRIAL_TOKEN` / Helm `license.key`. Check `GET /api/v1/license/status`. See [LICENSING.md](../LICENSING.md). |
| **Local** | Bootstrap admin from deploy secret (`RAGNAROK_ADMIN_PASSWORD` / bcrypt hash). Keep as break-glass when SSO is on. |
| **OIDC / SSO** | Keycloak or any OIDC IdP. Browser hits public authorize URL; backend token exchange may use the in-cluster IdP proxy. |
| **LDAP** | Settings UI / env (`RAGNAROK_LDAP_*`). |
| **JWT** | Bearer from login or OIDC exchange; refresh via `POST /api/v1/auth/refresh`. |

**Operator guide:** [OIDC.md](../OIDC.md) — provision Keycloak, `./scripts/deploy-remote.sh … --with-oidc`, verify `/api/v1/auth/config`.

**UI checks:** Settings → OIDC status / discovery; login page SSO link when `oidc_enabled` is true.

## Install sketch

1. Install KubeVirt on the cluster.
2. Deploy Ragnarok (Helm, Kustomize, or `./scripts/deploy-remote.sh <host> <user>`).
3. Optional SSO: provision IdP → redeploy with `--with-oidc` (see [OIDC.md](../OIDC.md)).
4. Open UI NodePort / Ingress; verify health: `GET /health`, `GET /ready`.

Customer package overview: [README.md](README.md). Full deploy: [DEPLOYMENT.md](../DEPLOYMENT.md).

## Related

- [Getting Started](getting-started.md)
- [OIDC / SSO](../OIDC.md)
- [Settings page](pages/admin/settings.md)

## Operate from the console (UX)

1. Open this route from the top nav, product localnav, or command palette and wait for live API data.
2. Use filters/search when present; drill into a row for detail.
3. For mutating actions: confirm role gates and impact before applying.
4. **Empty / fail:** Check service health, auth, and that required CRDs/backends for this domain are installed.
5. **Success:** Live data loads; created/updated objects appear without error toasts.

