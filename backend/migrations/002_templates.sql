-- VM Templates
CREATE TABLE IF NOT EXISTS vm_templates (
    id TEXT PRIMARY KEY,
    name TEXT UNIQUE NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    cpu INTEGER NOT NULL DEFAULT 2,
    memory TEXT NOT NULL DEFAULT '4Gi',
    disk TEXT NOT NULL DEFAULT '20Gi',
    image TEXT NOT NULL,
    source_type TEXT DEFAULT 'container_disk',
    network TEXT,
    auto_start INTEGER DEFAULT 1,
    ssh_keys TEXT DEFAULT '[]',
    labels TEXT DEFAULT '{}',
    created_by TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- SSH Keys per user
CREATE TABLE IF NOT EXISTS ssh_keys (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    name TEXT NOT NULL,
    public_key TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(user_id, name)
);

-- Snapshot schedules
CREATE TABLE IF NOT EXISTS snapshot_schedules (
    id TEXT PRIMARY KEY,
    vm_name TEXT NOT NULL,
    namespace TEXT NOT NULL,
    cron_expression TEXT NOT NULL,
    retention_count INTEGER DEFAULT 3,
    last_run TEXT,
    next_run TEXT,
    enabled INTEGER DEFAULT 1,
    created_by TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Resource quotas
CREATE TABLE IF NOT EXISTS resource_quotas (
    id TEXT PRIMARY KEY,
    scope_type TEXT NOT NULL CHECK (scope_type IN ('namespace', 'user')),
    scope_value TEXT NOT NULL,
    max_vms INTEGER,
    max_cpu_cores INTEGER,
    max_memory_gb INTEGER,
    max_storage_gb INTEGER,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(scope_type, scope_value)
);

-- Notification channels
CREATE TABLE IF NOT EXISTS notification_channels (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    channel_type TEXT NOT NULL CHECK (channel_type IN ('webhook', 'slack', 'email', 'pagerduty')),
    config TEXT NOT NULL DEFAULT '{}',
    events TEXT NOT NULL DEFAULT '["incident","migration_failed","security"]',
    enabled INTEGER DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Cluster configurations (multi-cluster support)
-- NOTE: kubeconfig_path stores a file path, not raw credentials.
-- For production, use a secrets manager or encrypted storage for kubeconfigs.
CREATE TABLE IF NOT EXISTS clusters (
    id TEXT PRIMARY KEY,
    name TEXT UNIQUE NOT NULL,
    description TEXT,
    api_server_url TEXT NOT NULL,
    kubeconfig_path TEXT,  -- Path to kubeconfig file on disk (not raw credentials)
    is_default INTEGER DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
