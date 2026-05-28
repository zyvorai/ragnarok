-- Phases 741–790 + v5 vertical slices + finance trading + platform meta

CREATE TABLE IF NOT EXISTS platform_v6_activations (
    id TEXT PRIMARY KEY,
    phase_id INTEGER NOT NULL,
    username TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    activated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_v6_activations_phase ON platform_v6_activations(phase_id);

CREATE TABLE IF NOT EXISTS api_graphql_query_log (
    id TEXT PRIMARY KEY,
    username TEXT NOT NULL,
    query_text TEXT NOT NULL,
    variables_json TEXT NOT NULL DEFAULT '{}',
    status TEXT NOT NULL DEFAULT 'ok',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS autonomous_remediation_executions (
    id TEXT PRIMARY KEY,
    vm_id TEXT NOT NULL,
    action TEXT NOT NULL,
    policy TEXT NOT NULL,
    status TEXT NOT NULL,
    executed_by TEXT NOT NULL,
    detail_json TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS finance_trading_desks (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    region TEXT NOT NULL,
    asset_class TEXT NOT NULL,
    latency_budget_us INTEGER NOT NULL DEFAULT 500,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS finance_trading_ticks (
    id TEXT PRIMARY KEY,
    desk_id TEXT NOT NULL,
    symbol TEXT NOT NULL,
    price REAL NOT NULL,
    volume REAL NOT NULL,
    recorded_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (desk_id) REFERENCES finance_trading_desks(id)
);

CREATE INDEX IF NOT EXISTS idx_finance_ticks_desk ON finance_trading_ticks(desk_id, recorded_at DESC);

CREATE TABLE IF NOT EXISTS platform_meta_votes (
    id TEXT PRIMARY KEY,
    phase_id INTEGER NOT NULL,
    username TEXT NOT NULL,
    vote INTEGER NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS platform_changelog_entries (
    id TEXT PRIMARY KEY,
    version TEXT NOT NULL,
    title TEXT NOT NULL,
    body TEXT NOT NULL DEFAULT '',
    published_at TEXT NOT NULL DEFAULT (datetime('now'))
);
