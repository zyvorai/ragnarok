# Getting Started with Ragnarok

## What you need

See [Admin basics](admin-basics.md) for ports and auth. Summary:

- Kubernetes 1.28+ with **KubeVirt** already installed
- UI (NodePort often `:30061`) and API (`:30062` or in-cluster `:5010`)

## 1. Confirm evaluation token (binary package)

If you installed from the public binary tarball, keep `trial.token` beside
`./ragnarok` (or set `RAGNAROK_TRIAL_TOKEN`). Check:

```bash
curl -s http://<api-host>:5010/api/v1/license/status
```

See [LICENSING.md](../LICENSING.md). Helm installs use `--set license.key=<jwt>`.

## 2. Open the product

Open the Ragnarok UI (for example `http://<host>:30061`). Confirm the login page shows **API reachable**.

## 3. Sign in / authenticate

Three modes (configured by your operator):

| Mode | How |
|------|-----|
| **Local (break-glass)** | Username / password on the login form → JWT |
| **OIDC / SSO** | **Continue with OIDC / SSO** → your IdP → `/auth/callback` |
| **LDAP** | Same local form when LDAP is enabled (directory password) |

SSO wiring for operators is documented in [OIDC.md](../OIDC.md). End users only need an IdP account in a mapped group (e.g. `ragnarok-admins` → Admin).

Optional **TOTP MFA** applies to local accounts when org policy requires it (Settings → Account & security).

## 4. Orient yourself

Use the quick map on the [customer docs home](README.md), then open the home surface (`/`).

## 5. First workflows

Follow [Common workflows](workflows.md) for the shortest useful paths.

## Next steps

- [Using the Dashboard](using-the-dashboard.md)
- [Admin basics](admin-basics.md)
- [Page guides](pages/README.md)
- [OIDC / SSO install](../OIDC.md) (operators)
- [Licensing / trial.token](../LICENSING.md)
