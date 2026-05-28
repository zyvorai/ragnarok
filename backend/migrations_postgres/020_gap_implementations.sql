-- Gap closure: edge registry, cloud inventory sync, energy grid vertical slice

CREATE TABLE IF NOT EXISTS edge_clusters (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    region TEXT NOT NULL,
    latency_ms INTEGER NOT NULL DEFAULT 50,
    pools_ready INTEGER NOT NULL DEFAULT 0,
    endpoint_url TEXT,
    registered_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS cloud_inventory_snapshots (
    id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    instances_json TEXT NOT NULL,
    instance_count INTEGER NOT NULL,
    source TEXT NOT NULL DEFAULT 'manual',
    synced_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_cloud_inventory_provider ON cloud_inventory_snapshots(provider, synced_at DESC);

CREATE TABLE IF NOT EXISTS energy_grid_sites (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    region TEXT NOT NULL,
    capacity_mw DOUBLE PRECISION NOT NULL,
    renewable_pct DOUBLE PRECISION NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS energy_grid_readings (
    id TEXT PRIMARY KEY,
    site_id TEXT NOT NULL REFERENCES energy_grid_sites(id),
    load_mw DOUBLE PRECISION NOT NULL,
    carbon_g_per_kwh DOUBLE PRECISION NOT NULL,
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_energy_readings_site ON energy_grid_readings(site_id, recorded_at DESC);
