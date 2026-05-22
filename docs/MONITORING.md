# Monitoring

## Application metrics

Ragnarok exposes Prometheus metrics at:

```
GET /metrics
```

Includes HTTP request counts, latency, and error rates.

## VM metrics

Per-VM charts use Prometheus queries via `MetricsService`. Set `RAGNAROK_PROMETHEUS_URL` to your Prometheus server.

## Grafana

Set `RAGNAROK_GRAFANA_URL` to embed or link Grafana from Settings and Platform → Grafana.

Sample dashboard JSON: `docs/grafana/dashboard.json`.

## Network observability

`GET /api/v1/network-observability/aggregates` — pod traffic plus optional Cilium/Hubble series when scraped.

## Audit log

`GET /api/v1/audit` — mutation audit trail (admin).

## Alerts

Configure notification channels (Slack/webhook) under Settings; incidents can dispatch to configured channels.
