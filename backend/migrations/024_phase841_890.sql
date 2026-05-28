-- Phases 841-890 + vertical slices + production depth + multicloud + kata

CREATE TABLE IF NOT EXISTS platform_v8_activations (
    id TEXT PRIMARY KEY,
    phase_id INTEGER NOT NULL,
    username TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    activated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_v8_activations_phase ON platform_v8_activations(phase_id);

CREATE TABLE IF NOT EXISTS hyperscale_v7_clusters (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    region TEXT NOT NULL,
    node_count INTEGER NOT NULL DEFAULT 0,
    autoscale_enabled INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS quantum_edge_v6_nodes (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    region TEXT NOT NULL,
    qubit_capacity INTEGER NOT NULL DEFAULT 0,
    edge_tier TEXT NOT NULL DEFAULT 'standard',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS biotech_compute_labs (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    region TEXT NOT NULL,
    workload_type TEXT NOT NULL,
    gpu_slots INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS biotech_compute_runs (
    id TEXT PRIMARY KEY,
    lab_id TEXT NOT NULL,
    pipeline TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'queued',
    recorded_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (lab_id) REFERENCES biotech_compute_labs(id)
);

CREATE TABLE IF NOT EXISTS telco_5g_upfs (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    region TEXT NOT NULL,
    slice_id TEXT NOT NULL,
    latency_ms REAL NOT NULL DEFAULT 5.0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS telco_5g_sessions (
    id TEXT PRIMARY KEY,
    upf_id TEXT NOT NULL,
    subscriber_id TEXT NOT NULL,
    bandwidth_mbps REAL NOT NULL,
    recorded_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (upf_id) REFERENCES telco_5g_upfs(id)
);

CREATE TABLE IF NOT EXISTS climate_carbon_sites (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    region TEXT NOT NULL,
    baseline_tons_co2 REAL NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS climate_carbon_readings (
    id TEXT PRIMARY KEY,
    site_id TEXT NOT NULL,
    emissions_tons REAL NOT NULL,
    offset_tons REAL NOT NULL DEFAULT 0,
    recorded_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (site_id) REFERENCES climate_carbon_sites(id)
);

CREATE TABLE IF NOT EXISTS water_utility_plants (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    region TEXT NOT NULL,
    capacity_mld REAL NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS water_utility_flows (
    id TEXT PRIMARY KEY,
    plant_id TEXT NOT NULL,
    flow_mld REAL NOT NULL,
    quality_index REAL NOT NULL DEFAULT 1.0,
    recorded_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (plant_id) REFERENCES water_utility_plants(id)
);

CREATE TABLE IF NOT EXISTS multicloud_live_sync_log (
    id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    method TEXT NOT NULL,
    instance_count INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL,
    detail_json TEXT NOT NULL DEFAULT '{}',
    synced_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS kata_hotplug_requests (
    id TEXT PRIMARY KEY,
    vm_id TEXT NOT NULL,
    resource_type TEXT NOT NULL,
    action TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    detail_json TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS swarm_robotics_fleet_events (
    id TEXT PRIMARY KEY,
    fleet_id TEXT NOT NULL,
    robot_id TEXT NOT NULL,
    event_type TEXT NOT NULL,
    detail_json TEXT NOT NULL DEFAULT '{}',
    recorded_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS mcp_transport_sessions (
    id TEXT PRIMARY KEY,
    server_id TEXT NOT NULL,
    transport TEXT NOT NULL,
    status TEXT NOT NULL,
    tools_discovered INTEGER NOT NULL DEFAULT 0,
    detail_json TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
