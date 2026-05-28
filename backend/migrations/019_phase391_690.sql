-- Phases 391–690: v4 phase activation log

CREATE TABLE IF NOT EXISTS platform_v4_activations (
    id TEXT PRIMARY KEY,
    phase_id INTEGER NOT NULL,
    username TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    activated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_v4_activations_phase ON platform_v4_activations(phase_id);
