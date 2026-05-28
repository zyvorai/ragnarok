-- Edge AI v8 vertical slice (phases 841-850)

CREATE TABLE IF NOT EXISTS edge_ai_sites (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    region TEXT NOT NULL,
    tier TEXT NOT NULL DEFAULT 'standard',
    gpu_slots INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS edge_ai_models (
    id TEXT PRIMARY KEY,
    site_id TEXT NOT NULL,
    name TEXT NOT NULL,
    framework TEXT NOT NULL DEFAULT 'onnx',
    version TEXT NOT NULL DEFAULT '1.0',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (site_id) REFERENCES edge_ai_sites(id)
);

CREATE TABLE IF NOT EXISTS edge_ai_jobs (
    id TEXT PRIMARY KEY,
    site_id TEXT NOT NULL,
    model_id TEXT,
    status TEXT NOT NULL DEFAULT 'queued',
    input_ref TEXT NOT NULL DEFAULT '',
    recorded_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (site_id) REFERENCES edge_ai_sites(id),
    FOREIGN KEY (model_id) REFERENCES edge_ai_models(id)
);

CREATE INDEX IF NOT EXISTS idx_edge_ai_models_site ON edge_ai_models(site_id);
CREATE INDEX IF NOT EXISTS idx_edge_ai_jobs_site ON edge_ai_jobs(site_id, recorded_at DESC);
