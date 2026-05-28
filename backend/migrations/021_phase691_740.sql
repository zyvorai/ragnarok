-- Phases 691–740: v5 phase activation log + agentic platform vertical

CREATE TABLE IF NOT EXISTS platform_v5_activations (
    id TEXT PRIMARY KEY,
    phase_id INTEGER NOT NULL,
    username TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    activated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_v5_activations_phase ON platform_v5_activations(phase_id);

CREATE TABLE IF NOT EXISTS agentic_tools (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    category TEXT NOT NULL,
    endpoint TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    enabled INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS agentic_runs (
    id TEXT PRIMARY KEY,
    tool_id TEXT NOT NULL,
    username TEXT NOT NULL,
    input_json TEXT NOT NULL DEFAULT '{}',
    status TEXT NOT NULL DEFAULT 'completed',
    output_json TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (tool_id) REFERENCES agentic_tools(id)
);

CREATE INDEX IF NOT EXISTS idx_agentic_runs_tool ON agentic_runs(tool_id, created_at DESC);
