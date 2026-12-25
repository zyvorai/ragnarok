# Licensing & the 30-Day Trial

> **Free, with no order** (Free Use Addendum): evaluate on any number of nodes for 60 days (no production use), or run up to 3 nodes for your own internal operations, production included. Where this page says a paid order or licence is needed, it means use beyond these grants.

Ragnarok is **proprietary**. Evaluation uses a **signed trial token** (Ed25519 /
EdDSA JWT) — the same design as Veyron. There is **no** `license_state` /
`first_seen_at` database clock: expiry lives inside the token.

> **FluxVM is free** (Apache-2.0). Do not apply Ragnarok tokens to FluxVM, and
> do not copy `scripts/trial-tool.py` or `secrets/` into the public FluxVM
> repository or customer FluxVM tarballs.

## How the trial works

- Customer packages ship a `trial.token` beside the binary (typically 30 days),
  or operators set `RAGNAROK_TRIAL_TOKEN` / `RAGNAROK_LICENSE_KEY`.
- The binary embeds only the **public** verification key. Forging or extending
  a token requires Zyvor's private key.
- While the token is valid, every feature works — nothing is crippled.
- After `exp`, authenticated API calls return `402 Payment Required`
  (`code: "LICENSE_EXPIRED"`). `/health`, `/ready`, `/api/v1/auth/login`, and
  `/api/v1/license/status` keep working.

## Check trial status

```bash
curl -s https://<your-ragnarok-host>/api/v1/license/status | jq
```

```json
{
  "licensed": true,
  "trialActive": true,
  "trialExpired": false,
  "trialDaysRemaining": 17,
  "licensee": "Acme evaluation",
  "keyExpiresAt": "2026-09-23",
  "contact": "sales@zyvor.dev",
  "design": "signed-trial-token"
}
```

## Installing a token

Contact **sales@zyvor.dev**, then set it one of these ways.

### 1. File (bare binary package)

```bash
# next to ./ragnarok
cp /path/from/sales/trial.token ./trial.token
```

### 2. Environment variable

```bash
export RAGNAROK_TRIAL_TOKEN="<jwt from sales@zyvor.dev>"
# or legacy alias:
export RAGNAROK_LICENSE_KEY="<jwt>"
```

### 3. Helm

```bash
helm upgrade --install ragnarok ./charts/ragnarok \
  --namespace ragnarok-system --create-namespace \
  --set license.key="<jwt>"
```

Or use `license.existingSecret` with data key `license.key`.

## Sales tooling (private repo only)

```bash
python3 scripts/trial-tool.py keygen
python3 scripts/trial-tool.py issue --who "Acme Corp" --days 30 -o trial.token
```

Product claim: `ragnarok-trial`. Paste a rotated public key into
`backend/src/licensing.rs` (`TRIAL_PUBLIC_KEY_B64`).

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `402 LICENSE_EXPIRED` | Missing / invalid / expired token | Install a fresh signed `trial.token` and restart |
| `licensed: false` with a key set | Wrong product tag / typo / HMAC-era key | Re-issue with `trial-tool.py` (Ed25519 JWT) |
| Trial "extended" by wiping the DB | Not possible under this design | Expiry is in the token, not the database |

See also: [HELM.md](HELM.md), [PRODUCTION.md](PRODUCTION.md), [AFTER-TRIAL.md](AFTER-TRIAL.md).
