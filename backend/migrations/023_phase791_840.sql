-- Phases 791–840 + sovereign v3 + defense tactical + agentic MCP + transformer NLP

CREATE TABLE IF NOT EXISTS platform_v7_activations (
    id TEXT PRIMARY KEY,
    phase_id INTEGER NOT NULL,
    username TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    activated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_v7_activations_phase ON platform_v7_activations(phase_id);

CREATE TABLE IF NOT EXISTS sovereign_federation_peers (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    region TEXT NOT NULL,
    trust_domain TEXT NOT NULL,
    attestation_policy TEXT NOT NULL DEFAULT 'strict',
    status TEXT NOT NULL DEFAULT 'pending',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS sovereign_federation_events (
    id TEXT PRIMARY KEY,
    peer_id TEXT NOT NULL,
    event_type TEXT NOT NULL,
    detail_json TEXT NOT NULL DEFAULT '{}',
    recorded_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (peer_id) REFERENCES sovereign_federation_peers(id)
);

CREATE TABLE IF NOT EXISTS defense_tactical_units (
    id TEXT PRIMARY KEY,
    callsign TEXT NOT NULL,
    theater TEXT NOT NULL,
    classification TEXT NOT NULL DEFAULT 'CUI',
    readiness_pct REAL NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS defense_tactical_missions (
    id TEXT PRIMARY KEY,
    unit_id TEXT NOT NULL,
    mission_code TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'planned',
    recorded_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (unit_id) REFERENCES defense_tactical_units(id)
);

CREATE INDEX IF NOT EXISTS idx_defense_missions_unit ON defense_tactical_missions(unit_id, recorded_at DESC);

CREATE TABLE IF NOT EXISTS agentic_mcp_servers (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    transport TEXT NOT NULL DEFAULT 'stdio',
    endpoint TEXT NOT NULL,
    tools_json TEXT NOT NULL DEFAULT '[]',
    enabled INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS transformer_nlp_inferences (
    id TEXT PRIMARY KEY,
    username TEXT NOT NULL,
    prompt TEXT NOT NULL,
    intent TEXT NOT NULL,
    confidence REAL NOT NULL,
    tokens_json TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
