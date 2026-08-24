# After the Ragnarok Trial

Ragnarok is proprietary (Ephemera remains free / Apache-2.0). After the signed
evaluation `trial.token` expires, you need a renewed signed token / commercial licence.

## Get a Commercial Licence

Email **[sales@zyvor.dev](mailto:sales@zyvor.dev)** with subject: `Ragnarok licence request`

Include:
- Cluster size (number of nodes / VMs)
- Primary use case (AI operations / confidential computing / cost optimization)
- Preferred contract length (annual / multi-year)

We respond within one business day.

## Apply Your Signed Token

```bash
# Bare binary: place trial.token next to ./ragnarok, or:
export RAGNAROK_TRIAL_TOKEN="<jwt from sales>"

# Helm: store the JWT in a Secret
kubectl create secret generic ragnarok-license \
  --from-literal=license.key="<jwt from sales>" \
  -n ragnarok-system

helm upgrade ragnarok oci://ghcr.io/hypersdk/charts/ragnarok \
  --reuse-values \
  --set license.existingSecret="ragnarok-license" \
  -n ragnarok-system

kubectl -n ragnarok-system rollout restart deployment/ragnarok-backend
```

## Verify

```bash
curl -s https://<host>/api/v1/license/status | jq
# {"licensed":true,"licensee":"Acme Corp","design":"signed-trial-token",...}
```

Sales operators mint tokens only from the private Ragnarok repo:
`python3 scripts/trial-tool.py issue --who "Acme Corp" --days 365 -o trial.token`
— never ship that script or `secrets/` publicly.
