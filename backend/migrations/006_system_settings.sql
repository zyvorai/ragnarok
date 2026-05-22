-- LDAP UI settings, notification dedup, GitOps VM reconcile state

CREATE TABLE IF NOT EXISTS system_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS notification_sent (
    incident_id TEXT PRIMARY KEY,
    sent_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS gitops_vm_reconcile (
    id TEXT PRIMARY KEY,
    repository_id TEXT NOT NULL,
    vm_name TEXT NOT NULL,
    namespace TEXT NOT NULL,
    action TEXT NOT NULL,
    status TEXT NOT NULL,
    message TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_gitops_vm_reconcile_repo ON gitops_vm_reconcile(repository_id, created_at);
