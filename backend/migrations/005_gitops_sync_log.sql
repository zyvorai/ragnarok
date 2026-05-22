-- GitOps sync history for UI timeline

CREATE TABLE IF NOT EXISTS gitops_sync_log (
    id TEXT PRIMARY KEY,
    repository_id TEXT NOT NULL,
    status TEXT NOT NULL,
    message TEXT,
    created_at TEXT NOT NULL,
    FOREIGN KEY (repository_id) REFERENCES gitops_repositories(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_gitops_sync_log_repo ON gitops_sync_log(repository_id);
