-- Phases 191–390: v3 phase activation log

CREATE TABLE IF NOT EXISTS platform_v3_activations (
    id TEXT PRIMARY KEY,
    phase_id INTEGER NOT NULL,
    username TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    activated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_v3_activations_phase ON platform_v3_activations(phase_id);
