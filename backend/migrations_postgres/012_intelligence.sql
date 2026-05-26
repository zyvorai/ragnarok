-- Intelligence engine persistence (PostgreSQL).

CREATE TABLE IF NOT EXISTS intelligence_baselines (
    vm_id TEXT NOT NULL,
    metric TEXT NOT NULL,
    window_hours INTEGER NOT NULL DEFAULT 24,
    mean_value DOUBLE PRECISION NOT NULL,
    std_value DOUBLE PRECISION NOT NULL,
    sample_count INTEGER NOT NULL DEFAULT 0,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (vm_id, metric, window_hours)
);

CREATE TABLE IF NOT EXISTS copilot_sessions (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    scope_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS copilot_messages (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES copilot_sessions(id),
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    response_json JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_copilot_messages_session ON copilot_messages(session_id);

CREATE TABLE IF NOT EXISTS remediation_runs (
    id TEXT PRIMARY KEY,
    vm_id TEXT NOT NULL,
    action TEXT NOT NULL,
    status TEXT NOT NULL,
    rollback_ref TEXT,
    detail_json JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_remediation_runs_vm ON remediation_runs(vm_id);

CREATE TABLE IF NOT EXISTS incident_graph_snapshots (
    incident_id TEXT PRIMARY KEY,
    graph_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS cluster_links (
    id TEXT PRIMARY KEY,
    source_cluster_id TEXT NOT NULL,
    target_cluster_id TEXT NOT NULL,
    latency_ms DOUBLE PRECISION,
    bandwidth_mbps DOUBLE PRECISION,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
