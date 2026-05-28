# Ragnarok built-in monitoring dashboards (v0.6.0)

Sample Grafana dashboard JSON and Prometheus query catalog served via API:

```bash
GET /api/v1/observability/dashboards
GET /api/v1/observability/dashboards/confidential-fabric
```

Set `RAGNAROK_GRAFANA_URL` (or `GRAFANA_URL`) on the backend to embed dashboards in the UI.

Import sample panels into Grafana using the `sample_json` field from the detail API, or point Grafana at your Prometheus scraper with the listed `prometheus_queries`.
