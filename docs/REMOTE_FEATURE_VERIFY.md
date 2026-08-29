# Remote feature verify pipeline

Reusable scripts to **test locally**, **deploy** to a remote K8s node, and **verify** the live API (including RBAC, MFA, sessions, and security settings).

## Quick start

```bash
# Full pipeline: cargo + npm auth tests → deploy → remote API smoke
DEPLOY_HOST=<ephemeral-ip> ./scripts/test-all-deploy-remote.sh --quick

# Verify only (after a prior deploy)
./scripts/verify-features-remote.sh <ephemeral-ip> operator

# Local tests only (no SSH deploy)
./scripts/test-all-deploy-remote.sh --skip-deploy --skip-verify
```

Lab host example: **<ephemeral-ip>** (user **operator**). Defaults match [`deploy-all-remote.sh`](../scripts/deploy-all-remote.sh): `DEPLOY_HOST=<ephemeral-ip>`, `DEPLOY_USER=operator`.

| URL | Port |
|-----|------|
| UI | `http://<host>:30061` |
| API | `http://<host>:30062` |
| Login | `admin` / randomly generated per deploy — printed once by `deploy-prod.sh`/`deploy-all-remote.sh` and saved to `~/.ragnarok/deploy-<host>.env` |

## Scripts

| Script | Purpose |
|--------|---------|
| [`scripts/test-all-deploy-remote.sh`](../scripts/test-all-deploy-remote.sh) | Orchestrator: local tests → deploy → verify |
| [`scripts/verify-features-remote.sh`](../scripts/verify-features-remote.sh) | Remote API smoke only (SSH + curl on node) |
| [`scripts/lib/remote-api-smoke.sh`](../scripts/lib/remote-api-smoke.sh) | Shared smoke library (health, login, RBAC/MFA/sessions) |
| [`scripts/deploy-all-remote.sh`](../scripts/deploy-all-remote.sh) | Deploy (phase 7 uses minimal smoke) |

## Flags (`test-all-deploy-remote.sh`)

| Flag | Effect |
|------|--------|
| `--quick` | Forward to deploy: skip compile/image build |
| `--with-deps` | Forward to deploy: bootstrap OS deps on host |
| `--skip-local` | Skip `cargo test` and `npm run test:auth` |
| `--skip-deploy` | Skip deploy |
| `--skip-verify` | Skip remote smoke |
| `--e2e` | Run permission/MFA Playwright specs (mocked, local preview) |

## Environment

| Variable | Default | Description |
|----------|---------|-------------|
| `DEPLOY_HOST` | `<ephemeral-ip>` | Remote SSH host |
| `DEPLOY_USER` | `operator` | SSH user |
| `DEPLOY_PASS` | (empty) | SSH password (`sshpass` if set) |
| `ADMIN_PASS` | (required) | API login password for smoke — no default; export it, or let the scripts source it from `~/.ragnarok/deploy-<host>.env` (written by a prior `deploy-prod.sh`/`deploy-all-remote.sh` run) |
| `API_PORT` | `30062` | Backend NodePort |
| `UI_PORT` | `30061` | Frontend NodePort |
| `USE_GHCR_IMAGES` | (unset) | Pass through to deploy when set |

## API checks (full smoke)

- `GET /health`, `GET /ready`
- `POST /api/v1/auth/login`
- `GET /api/v1/auth/permissions`, `/vms`, `/metrics/cluster`, `/rbac/matrix`
- `GET /api/v1/rbac/custom-roles`, `/namespaces`
- `GET /api/v1/auth/mfa/status`, `/auth/sessions`
- `GET /api/v1/settings/security`

Deploy phase 7 runs **minimal** smoke (UI + health + login + vms + matrix).

## Troubleshooting

| Symptom | Action |
|---------|--------|
| Smoke `000` / connection refused | `kubectl get pods -n ragnarok`; wait for rollout |
| Login 401 | Confirm secret `ragnarok-secrets` and that `ADMIN_PASS` matches the password saved in `~/.ragnarok/deploy-<host>.env` from the deploy |
| 403 on `/settings/security` | Expected for non-admin; smoke uses admin login |
| MFA `mfa_required` on admin | Disable org require-MFA or enable MFA on admin in Settings |

## Makefile

```bash
make test-deploy-remote      # runs test-all-deploy-remote.sh
make verify-features-remote  # runs verify-features-remote.sh (uses DEPLOY_HOST)
```
