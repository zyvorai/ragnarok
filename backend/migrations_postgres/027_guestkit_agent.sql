-- GuestKit guest agent: push registration, heartbeat/report state, remediation actions.

CREATE TABLE IF NOT EXISTS guestkit_agents (
    id TEXT PRIMARY KEY,
    namespace TEXT NOT NULL,
    vm_name TEXT NOT NULL,
    hostname TEXT NOT NULL,
    agent_version TEXT NOT NULL,
    registered_at TEXT NOT NULL DEFAULT (to_char(NOW() AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS')),
    last_seen_at TEXT
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_guestkit_agents_vm ON guestkit_agents(namespace, vm_name);

CREATE TABLE IF NOT EXISTS guestkit_agent_state (
    agent_id TEXT PRIMARY KEY,
    heartbeat_json TEXT,
    report_json TEXT,
    updated_at TEXT NOT NULL DEFAULT (to_char(NOW() AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS')),
    FOREIGN KEY (agent_id) REFERENCES guestkit_agents(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS guestkit_action_requests (
    id TEXT PRIMARY KEY,
    agent_id TEXT NOT NULL,
    action TEXT NOT NULL,
    params_json TEXT NOT NULL DEFAULT '{}',
    status TEXT NOT NULL DEFAULT 'pending',
    requested_by TEXT NOT NULL,
    requested_at TEXT NOT NULL DEFAULT (to_char(NOW() AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS')),
    decided_by TEXT,
    decided_at TEXT,
    result_json TEXT,
    FOREIGN KEY (agent_id) REFERENCES guestkit_agents(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_guestkit_action_requests_agent ON guestkit_action_requests(agent_id);
CREATE INDEX IF NOT EXISTS idx_guestkit_action_requests_status ON guestkit_action_requests(status);
