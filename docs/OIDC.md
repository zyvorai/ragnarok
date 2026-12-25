# OIDC / SSO (Keycloak and compatible IdPs)

Wire enterprise single sign-on so browsers authenticate at your IdP while the Ragnarok backend exchanges tokens safely from the cluster.

**Customer-facing sign-in:** [Getting Started](customer/getting-started.md) · [Admin basics](customer/admin-basics.md) · Settings OIDC panel in the UI (`/settings`).

## Architecture

```
Browser  ──authorize──►  Public IdP  (OIDC_AUTHORIZATION_ENDPOINT / issuer)
   │
   └── code ──► Ragnarok UI (/auth/callback)
                    │
                    └── POST /api/v1/auth/oidc/token
                              │
                              ▼
                    Ragnarok backend
                              │
              token + userinfo │  (when pod egress to IdP is blocked)
                              ▼
              ragnarok-oidc-idp-proxy  (ns ragnarok-oidc, hostNetwork nginx)
                              │
                              ▼
                         Public IdP
```

- **Browser** always uses the **public** issuer authorize URL.
- **Backend** prefers explicit `OIDC_TOKEN_ENDPOINT` / `OIDC_USERINFO_ENDPOINT` (no discovery on the login path). With `--with-oidc`, deploy points those at the in-cluster proxy Service.
- Do **not** hand-install socat or host proxies — use `k8s/base/oidc-idp-proxy.yaml` via deploy scripts only.

## 1. Provision the IdP (Keycloak)

```bash
# Optional overrides:
#   KEYCLOAK_URL=http://idp:30180
#   RAGNAROK_OIDC_REDIRECT_URI=http://<ui-host>:30061/auth/callback
./scripts/provision-keycloak-ragnarok-oidc.sh
```

Creates realm `ragnarok`, confidential client `ragnarok`, groups `ragnarok-admins` / `ragnarok-developers`, Group Membership mapper (`groups` claim), demo user `admin` / `<choose-a-password>` in `ragnarok-admins`, and `sslRequired=NONE` for HTTP-only labs.

Prints `OIDC_CLIENT_SECRET` — pass it at deploy time; never commit it.

Keycloak rules that matter for Ragnarok:

| Rule | Why |
|------|-----|
| Redirect URI = SPA `/auth/callback` | Not a backend-only path |
| Scopes `openid profile email` only | Put `groups` on the client mapper; do not add `groups` as a scope |
| No PKCE required on the client | SPA currently exchanges the code without `code_challenge` |
| HTTP labs: `sslRequired=NONE` | Otherwise discovery / token calls fail with “HTTPS required” |

Env template: [`contrib/zyvorai-oidc-keycloak.env.example`](../contrib/zyvorai-oidc-keycloak.env.example).

## 2. Deploy with OIDC (scripted)

```bash
set -a && source contrib/zyvorai-oidc-keycloak.env.example && set +a

RAGNAROK_ADMIN_PASSWORD='<choose-a-password>' \
OIDC_CLIENT_SECRET='<from provision script>' \
  ./scripts/deploy-remote.sh <host> <user> --with-oidc
```

Equivalents: `RAGNAROK_DEPLOY_WITH_OIDC=1`, or the same flags on `scripts/deploy-all-remote.sh`.

What `--with-oidc` does:

1. Writes gitignored `k8s/base/oidc-env.generated.env` (authorize = public IdP; token/userinfo = `http://ragnarok-oidc-idp-proxy.ragnarok-oidc.svc.cluster.local/...`).
2. On the remote host, runs [`scripts/lib/apply-oidc-remote.sh`](../scripts/lib/apply-oidc-remote.sh): applies the proxy Deployment/Service/NetworkPolicy and `kubectl set env` on `ragnarok-backend`.
3. Sets local break-glass from `RAGNAROK_ADMIN_PASSWORD` (hashed into the deploy secret).

If PacketWolf/admission webhooks break NetworkPolicy apply, use `SKIP_NETWORK_POLICIES=true` for that deploy (proxy + OIDC env still apply).

## 3. Environment reference

Either `RAGNAROK_OIDC_*` or unprefixed `OIDC_*` is accepted (`env_first`).

| Variable | Role |
|----------|------|
| `OIDC_ISSUER` | Issuer URL, e.g. `http://idp:30180/realms/ragnarok` |
| `OIDC_CLIENT_ID` / `OIDC_CLIENT_SECRET` | Confidential client |
| `OIDC_REDIRECT_URI` | `http://<ui>:30061/auth/callback` (or Ingress URL) |
| `OIDC_AUTHORIZATION_ENDPOINT` | Public authorize URL (browser) |
| `OIDC_TOKEN_ENDPOINT` | Backend token URL (proxy Service when using `--with-oidc`) |
| `OIDC_USERINFO_ENDPOINT` | Backend userinfo URL (same) |
| `RAGNAROK_OIDC_ADMIN_GROUPS` | IdP groups → Admin (default `ragnarok-admins`) |
| `RAGNAROK_OIDC_DEVELOPER_GROUPS` | IdP groups → Developer (default `ragnarok-developers`) |

Full table: [CONFIGURATION.md](CONFIGURATION.md). Proxy manifest: [`k8s/base/oidc-idp-proxy.yaml`](../k8s/base/oidc-idp-proxy.yaml).

## 4. Verify

```bash
# Public auth config (UI uses this for the SSO button)
curl -sS http://<api-host>:30062/api/v1/auth/config | jq '{oidc_enabled, oidc_authorize_url, local_enabled}'

# Proxy healthy (from a node that can reach ClusterIP, or via kubectl)
kubectl -n ragnarok-oidc get pods,svc -l app=ragnarok-oidc-idp-proxy
```

In the browser:

1. Open UI → **Continue with OIDC / SSO** → IdP login → land on dashboard (toast: Signed in with OIDC).
2. Sign out → local **admin** / break-glass password still works when `local_enabled` / `local_fallback` are true.

Admin UI: **Settings** → OIDC status / test discovery (`OidcSettingsPanel`).

### API-level smoke (no browser)

Useful when validating `--with-oidc` on a remote NodePort deploy:

```bash
# 1) Discovery / SSO button inputs
curl -sS "http://<api-host>:30062/api/v1/auth/config" \
  | jq '{oidc_enabled, oidc_authorize_url, local_enabled}'

# 2) After Keycloak login in a browser, exchange the ?code= from the callback:
curl -sS -X POST "http://<api-host>:30062/api/v1/auth/oidc/token" \
  -H 'Content-Type: application/json' \
  -d '{"code":"<auth-code>","redirect_uri":"http://<ui-host>:30061/auth/callback"}' \
  | jq -r .access_token

# 3) Authenticated API (replace TOKEN)
curl -sS -H "Authorization: Bearer TOKEN" "http://<api-host>:30062/api/v1/vms" | jq .
```

Lab reference (verified): UI/API NodePorts `30061` / `30062`, Keycloak
`http://<ephemeral-ip>:30180/realms/ragnarok`, break-glass `admin` / local password,
OIDC user in group `ragnarok-admins`.

## 5. Troubleshooting

| Symptom | Likely cause | Fix |
|---------|--------------|-----|
| SSO button missing | `oidc_enabled` false | Issuer + client id/secret not on backend |
| Callback hangs / “Cannot reach the server” | Backend still discovering IdP directly; pods cannot reach IdP | Redeploy with fixed binary + `--with-oidc` endpoints via proxy |
| `Missing parameter: code_challenge_method` | PKCE required on Keycloak client | Disable PKCE requirement (provision script does this) |
| HTTPS required | Realm forces SSL | `sslRequired=NONE` for HTTP labs |
| Token exchange 401 | Wrong secret / redirect URI | Re-provision client; match `OIDC_REDIRECT_URI` exactly |
| Proxy CrashLoop / hostNetwork denied | Deployed into restricted `ragnarok` ns | Proxy must live in `ragnarok-oidc` (privileged PSS) — use apply script |

## Related

- [DEPLOYMENT.md](DEPLOYMENT.md) — remote deploy flags  
- [SECURITY-HARDENING.md](SECURITY-HARDENING.md) — production auth checklist  
- [frontend/docs/AUTH.md](../frontend/docs/AUTH.md) — SPA routes and OIDC callback  
- [customer/admin-basics.md](customer/admin-basics.md) — operator ports and sign-in modes  
