# Frontend authentication

Ragnarok’s sign-in UI is a premium split-panel shell with shared auth utilities under `src/auth/`.

## Routes

| Path | Component | Guard |
|------|-----------|--------|
| `/login` | `Login` | `GuestRoute` |
| `/auth/callback` | `OidcCallback` | `GuestRoute` (lazy) |
| `/*` (app) | `Layout` | `ProtectedRoute` |

## OIDC / SSO (SPA)

1. `GET /api/v1/auth/config` → when `oidc_enabled`, login shows **Continue with OIDC / SSO** using `oidc_authorize_url` (public IdP).
2. IdP redirects to `/auth/callback?code=…`.
3. SPA `POST /api/v1/auth/oidc/token` with the code; backend exchanges via `OIDC_TOKEN_ENDPOINT` (often the in-cluster IdP proxy) and returns a Ragnarok JWT.

Operator install: [docs/OIDC.md](../../docs/OIDC.md). Do not point the browser at the in-cluster proxy URL.

## Session storage

- **Access/refresh tokens** and user profile: `sessionStorage` via Zustand (`ragnarok-auth`).
- **Remember username**: `localStorage` only (never the password).
- **Theme / language**: `localStorage`.

## Cross-tab sync

`authBroadcast` uses `BroadcastChannel` with a `localStorage` fallback. On login, the issuing tab broadcasts token + user so other tabs on `/login` can call `performLogin({ broadcast: false })`. Logout clears all tabs and redirects non-auth routes to `/login?reason=signed_out` (via state).

## MFA and sessions

- **TOTP MFA**: Settings → Account & security. Setup returns a secret and `otpauth://` URL; confirm with a 6-digit code. Backup codes can be regenerated (shown once; stored hashed server-side).
- **Login MFA step**: If the API returns `mfa_required`, the login form shows a second factor field (`mfa_code` on `POST /api/v1/auth/login`). Backup codes (8 characters) are accepted in the same field.
- **Org policy**: Admins with `settings_admin` can enable **Require MFA for local accounts** under Settings → Administration. LDAP/OIDC sign-in does not use local TOTP (federation handles authentication). Users without MFA enabled receive `mfa_setup_required` when policy is on.
- **Sessions**: Settings lists active sessions; revoke one or all. Admins can revoke all sessions for a user from `/users`.
- **`GET /api/v1/auth/permissions`** (and login payload) includes `allowed_namespaces` and `extra_permissions` for namespace scope UI.

## Session lifetime

- JWT `exp` is read client-side (`jwtExp.ts`) for warnings only (not verified).
- **Banner** (last 5 minutes): `SessionExpiryBanner` + manual “Stay signed in” (`refreshAuthSession`).
- **Idle extend**: activity while the banner is visible triggers silent refresh (≥2 min apart).
- **Focus extend**: returning to the tab refreshes if expiry is within 10 minutes (≥1 min apart).
- **401 handling**: Axios interceptor in `services/api.ts` refreshes once, then `performLogout` + `redirectToLogin("session_expired")`.

## Theming

Default login accent is **steel** (`login-page-steel`). Override with `VITE_LOGIN_ACCENT` (`violet`, `cyan`, etc.).

## i18n

English and Spanish keys live under `auth.*`, `login.*`, `session.*`, and `notFound.*` in `src/locales/`.

## E2E

Playwright specs in `/e2e/tests/` run against `npm run preview` (see root `Makefile` `test-e2e`).

| Spec | Coverage |
|------|----------|
| `smoke.spec.ts` | Login shell, auth redirects |
| `auth.spec.ts` | Form a11y, password toggle, banners, OIDC error |
| `login-flow.spec.ts` | Mocked API login → dashboard |
| `logout-flow.spec.ts` | Logout → signed-out banner |
| `login-rate-limit.spec.ts` | HTTP 429 countdown on login |
| `not-found-auth.spec.ts` | Authenticated 404 page |
| `cross-tab-logout.spec.ts` | BroadcastChannel logout sync |
| `remember-username.spec.ts` | Remember-me localStorage |
| `oidc-callback.spec.ts` | Mock OIDC code exchange → dashboard |
| `oidc-login-ui.spec.ts` | SSO link when OIDC enabled |
| `cross-tab-login.spec.ts` | Login broadcast to another tab |
| `login-redirect.spec.ts` | Post-login return to `from` path |
| `login-errors.spec.ts` | Invalid credentials UI |
| `login-ldap.spec.ts` | LDAP hint when enabled |
| `login-light-theme.spec.ts` | Light theme on login |
| `session-extend.spec.ts` | Expiry banner + failed refresh toast |
| `session-extend-success.spec.ts` | Successful stay signed in |
| `login-ldap-oidc.spec.ts` | LDAP hint + OIDC link together |
| `session-banner-dismiss.spec.ts` | Dismiss session expiry banner |
| `session-focus-refresh.spec.ts` | Silent refresh on tab focus |
| `login-violet-accent.spec.ts` | Violet accent (violet preview build only) |
| `session-banner-i18n.spec.ts` | Spanish session expiry banner |
| `session-focus-refresh-failure.spec.ts` | Focus refresh failure stays signed in |
| `session-expired-redirect.spec.ts` | Expired JWT → login with `session_expired` |
| `login-session-expired-i18n.spec.ts` | Spanish session-expired login banner |
| `login-reachability-retry.spec.ts` | Tab-focus retry after API offline |
| `login-reachability-degraded.spec.ts` | Degraded API status and hint |
| `login-reachability-degraded-retry.spec.ts` | Tab-focus retry after degraded |
| `login-auth-config-error.spec.ts` | Auth config error + retry recovery |
| `login-auth-config-i18n.spec.ts` | Spanish auth config error |
| `login-auth-config-focus-retry.spec.ts` | Tab-focus retry after config error |
| `login-auth-methods-loading.spec.ts` | Auth methods loading → OIDC |
| `login-build-info.spec.ts` | Version label on login |
| `login-caps-lock.spec.ts` | Caps Lock warning on password field |
| `login-authenticated-guest.spec.ts` | Authenticated user redirected off `/login` |
| `permissions-mfa.spec.ts` | MFA required step on login |
| `settings-sessions.spec.ts` | Settings account tab; admin tab hidden for viewer |
| `permissions-viewer.spec.ts` | Nav and route guards for viewer role |
| `permissions-developer.spec.ts` | Developer cannot delete VMs |
| `permissions-forbidden-toast.spec.ts` | 403 toast on forbidden API |

`LoginAuthMethods` is covered in `frontend/src/components/auth/LoginAuthMethods.test.tsx`.
`LoginRateLimitNotice` is covered in `frontend/src/components/auth/LoginRateLimitNotice.test.tsx`.
`useCapsLockWarning` is covered in `frontend/src/hooks/useCapsLockWarning.test.ts`.
`LoginBackendStatus` is covered in `frontend/src/components/auth/LoginBackendStatus.test.tsx`.

Post-login redirects use `safeRedirectPath` (blocks open redirects and auth routes).

API stubs live in `e2e/fixtures/mockApi.ts` (`installAuthApiMocks`, `seedAuthenticatedSession`, `installReadyOffline`, `installReadyOnline`, `installReadyDegraded`, `installAuthConfigFailure`, `installDelayedOidcAuthConfig`).

`useAuthSessionSync` is covered in `frontend/src/hooks/useAuthSessionSync.test.tsx`.

`useSessionExpiryWarning` is covered in `frontend/src/hooks/useSessionExpiryWarning.test.ts`.

Optional violet-accent E2E (CI `playwright-violet` job): build with `VITE_LOGIN_ACCENT=violet`, preview on port 4174, and set `LOGIN_ACCENT_EXPECT=violet` when running Playwright.

`resolveLoginAccent` is covered in `frontend/src/auth/ragnarokLoginBrand.test.ts`.
`useIdleSessionExtend` is covered in `frontend/src/hooks/useIdleSessionExtend.test.ts`.
`useAuthHydrated` and `useLoginReachability` have unit tests under `frontend/src/hooks/`.

`refreshAuthSession` is covered in `frontend/src/services/refreshAuthSession.test.ts`.

### Unit tests

```bash
cd frontend && npm run test:auth
```

Runs auth utilities, hooks, and `components/auth/` specs only (CI runs this before the full suite).
