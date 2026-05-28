-- Phases 141–190: compliance exports + SaaS metering

CREATE TABLE IF NOT EXISTS compliance_export_jobs (
    id TEXT PRIMARY KEY,
    framework TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    requested_by TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS saas_meter_events (
    id TEXT PRIMARY KEY,
    tenant_id TEXT NOT NULL,
    metric TEXT NOT NULL,
    quantity REAL NOT NULL,
    recorded_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_meter_events_tenant ON saas_meter_events(tenant_id, recorded_at DESC);
