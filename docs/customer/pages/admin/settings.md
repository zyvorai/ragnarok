# Settings

## Purpose

Org and account settings — identity (OIDC/LDAP status), MFA, sessions, Grafana links, and administration toggles.

## When to use it

- Confirm SSO / OIDC is enabled after a `--with-oidc` deploy
- Enroll or manage TOTP MFA; revoke sessions
- Admins: require MFA for local accounts, review discovery against the IdP

## How to get there

- Route: `/settings`
- Nav: **Admin → Settings** (sidebar, command palette, or desktop nav)

## Operate from the console (UX)

1. Open `/settings` and wait for live data from Ragnarok.
2. **OIDC panel** — shows whether OIDC is enabled, issuer-related status, and a discovery test against the configured IdP (operators: full wiring in [OIDC.md](../../../OIDC.md)).
3. **Account & security** — MFA setup, backup codes, active sessions.
4. **Administration** (permission-gated) — org MFA policy and other admin toggles.

**Evaluation token:** operators can confirm licensing with `GET /api/v1/license/status` (`design: signed-trial-token`). End users see `402` on product APIs if the signed `trial.token` is missing or expired — see [LICENSING.md](../../../LICENSING.md).

If OIDC shows disabled, the backend is missing issuer/client env — redeploy with `--with-oidc` or set `OIDC_*` / `RAGNAROK_OIDC_*` (see [CONFIGURATION.md](../../../CONFIGURATION.md)).


5. **Empty / fail:** Check health, auth, and domain dependencies.
6. **Success:** Live data loads; mutations complete without error toasts.

## Related pages

- [Getting Started](../../getting-started.md)
- [Admin basics](../../admin-basics.md)
- [OIDC / SSO](../../../OIDC.md)
- [Page index](../../PAGE_INDEX.md)
