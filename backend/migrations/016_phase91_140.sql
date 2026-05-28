-- Phases 91–140: prompt audit, budget alerts, feature flags

CREATE TABLE IF NOT EXISTS prompt_audit_log (
    id TEXT PRIMARY KEY,
    username TEXT NOT NULL,
    prompt_hash TEXT NOT NULL,
    model TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS budget_alerts (
    id TEXT PRIMARY KEY,
    scope TEXT NOT NULL,
    threshold_usd REAL NOT NULL,
    created_by TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS platform_feature_flags (
    id TEXT PRIMARY KEY,
    flag_key TEXT UNIQUE NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 0,
    description TEXT NOT NULL DEFAULT '',
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_prompt_audit_created ON prompt_audit_log(created_at DESC);
