# Licensing & the 30-Day Trial

Ragnarok runs fully for **30 days from first startup** with no license key at all.
After that, a license key is required to keep using it. This page covers both sides:
running the trial, and installing a key.

## How the trial works

- The clock starts the first time the backend connects to its database — recorded once
  in the `license_state` table, so it survives pod restarts, redeploys, and upgrades.
  Only pointing at a brand-new (empty) database resets it.
- While the trial is active, every feature works exactly as licensed — nothing is
  crippled or watermarked.
- After 30 days, if no license key is set, the API responds `402 Payment Required`
  (`code: "LICENSE_EXPIRED"`) to authenticated requests. `/health`, `/ready`,
  `/api/v1/auth/login`, and `/api/v1/license/status` keep working so you can still sign
  in and see why.

## Check trial status

```bash
curl -s https://<your-ragnarok-host>/api/v1/license/status | jq
```

```json
{
  "licensed": false,
  "trialActive": true,
  "trialExpired": false,
  "trialDaysRemaining": 17,
  "firstSeenAt": "2026-08-02T14:03:11Z"
}
```

No authentication required — this endpoint is meant to back a "N days left in your
trial" banner in the UI or CLI.

## Installing a license key

Contact **sales@zyvor.dev** to receive a key, then set it one of three ways.

### 1. Environment variable (bare binary / Docker)

```bash
export RAGNAROK_LICENSE_KEY="<key from sales@zyvor.dev>"
```

### 2. Helm — inline value

```bash
helm upgrade --install ragnarok ./charts/ragnarok \
  --namespace ragnarok-system --create-namespace \
  --set license.key="<key from sales@zyvor.dev>"
```

This renders a `<release>-license` Secret and injects it as `RAGNAROK_LICENSE_KEY` on
the backend deployment (see `charts/ragnarok/templates/license-secret.yaml`).

### 3. Helm — pre-created Secret (preferred for GitOps)

```bash
kubectl create secret generic ragnarok-license \
  --namespace ragnarok-system \
  --from-literal=license.key="<key from sales@zyvor.dev>"
```

```yaml
# values.yaml
license:
  existingSecret: ragnarok-license
```

```bash
helm upgrade --install ragnarok ./charts/ragnarok \
  --namespace ragnarok-system -f values.yaml
```

A key takes effect on the next backend restart — no database changes needed, and it
never expires by itself.

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `402 LICENSE_EXPIRED` on every API call | Trial elapsed, no key set | Install a key (above) and restart the backend |
| Trial "restarted" after an upgrade | Expected — `first_seen_at` lives in the database, not the pod | Only a fresh/empty database resets the clock |
| `/api/v1/license/status` shows `trialActive: true` right after setting a key | Backend hasn't restarted yet | Roll the deployment (`kubectl rollout restart deploy/ragnarok-backend`) |

See also: [HELM.md](HELM.md) for general chart install/upgrade, [PRODUCTION.md](PRODUCTION.md) for production secrets handling.
