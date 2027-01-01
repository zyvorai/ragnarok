# After the Ragnarok Trial

Ragnarok is proprietary (FluxVM remains free / Apache-2.0). After the signed
evaluation `trial.token` expires, you need a renewed signed token / commercial licence.

## Get a Commercial Licence

Email **[sales@zyvor.dev](mailto:sales@zyvor.dev)** with subject: `Ragnarok licence request`

Include:
- Cluster size (number of nodes / VMs)
- Primary use case (AI operations / confidential computing / cost optimization)
- Preferred contract length (annual / multi-year)

We respond within one business day.

## Prices

Ragnarok is priced per managed cluster core per year: USD 15 (Professional) or USD 25 (Enterprise) excl. tax; in India INR 1,487 / 2,478 incl. 18% GST. Annual minimum USD 3,000 (INR 297,360), applied after discounts.

Prices: INR incl. 18% GST in India; US dollars excl. tax elsewhere (VAT, GST or sales tax added where applicable). Standard orders: pay online with Razorpay (UPI, card, netbanking). Bigger orders, team and volume orders, and customers outside India: we send a US-dollar invoice and you pay through Skydo (international bank transfer, or card/ACH through a secure Skydo link). Custom pricing: contact [sales@zyvor.dev](mailto:sales@zyvor.dev). Buy / get a quote: [zyvor.dev/buy](https://zyvor.dev/buy).

## Apply Your Signed Token

```bash
# Bare binary: place trial.token next to ./ragnarok, or:
export RAGNAROK_TRIAL_TOKEN="<jwt from sales>"

# Helm: store the JWT in a Secret
kubectl create secret generic ragnarok-license \
  --from-literal=license.key="<jwt from sales>" \
  -n ragnarok-system

# No chart is published: run this from your clone of the repository
helm upgrade ragnarok ./charts/ragnarok \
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
