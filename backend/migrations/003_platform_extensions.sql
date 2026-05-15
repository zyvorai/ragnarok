-- Roadmap: backup targets (S3/MinIO) + GitOps repo registry (v0.5 / v0.6)

CREATE TABLE IF NOT EXISTS backup_policies (
    id TEXT PRIMARY KEY,
    name TEXT UNIQUE NOT NULL,
    description TEXT,
    vm_selector TEXT NOT NULL DEFAULT '',
    namespace TEXT NOT NULL DEFAULT 'default',
    s3_endpoint TEXT NOT NULL,
    s3_bucket TEXT NOT NULL,
    s3_region TEXT,
    schedule_cron TEXT NOT NULL,
    retention_days INTEGER NOT NULL DEFAULT 7,
    enabled INTEGER NOT NULL DEFAULT 1,
    created_by TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_backup_policies_namespace ON backup_policies(namespace);

CREATE TABLE IF NOT EXISTS gitops_repositories (
    id TEXT PRIMARY KEY,
    name TEXT UNIQUE NOT NULL,
    repo_url TEXT NOT NULL,
    branch TEXT NOT NULL DEFAULT 'main',
    path TEXT NOT NULL DEFAULT 'manifests',
    cluster_id TEXT,
    tool TEXT NOT NULL DEFAULT 'flux' CHECK (tool IN ('flux', 'argocd')),
    last_sync_status TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_gitops_repositories_cluster ON gitops_repositories(cluster_id);
