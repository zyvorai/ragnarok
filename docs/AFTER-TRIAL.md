# After the Ragnarok Trial

## Get a Commercial Licence

Email **[sales@zyvor.dev](mailto:sales@zyvor.dev)** with subject: `Ragnarok licence request`

Include:
- Cluster size (number of nodes / VMs)
- Primary use case (AI operations / confidential computing / cost optimization)
- Preferred contract length (annual / multi-year)

We respond within one business day.

## Apply Your Licence Key

```bash
# 1. Store the key in a Secret
kubectl create secret generic ragnarok-license \
  --from-literal=license.key="<your-key>" \
  -n ragnarok-system

# 2. Upgrade (no reinstall needed)
helm upgrade ragnarok oci://ghcr.io/hypersdk/charts/ragnarok \
  --version 0.4.0 \
  --reuse-values \
  --set license.existingSecret="ragnarok-license" \
  -n ragnarok-system

# 3. Restart to pick up the key
kubectl -n ragnarok-system rollout restart deployment/ragnarok-backend
```

## Verify the Key

```bash
kubectl -n ragnarok-system logs deployment/ragnarok-backend | grep -i "licence"
# Expected: Ragnarok licence: <your-org> — valid until <date>
```
