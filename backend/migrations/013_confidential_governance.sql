-- Trust domains, confidential audit, confidential quota columns

CREATE TABLE IF NOT EXISTS trust_domains (
    id TEXT PRIMARY KEY,
    name TEXT UNIQUE NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    allowed_pools TEXT NOT NULL DEFAULT '[]',
    namespace_bindings TEXT NOT NULL DEFAULT '[]',
    spiffe_trust_domain TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS confidential_audit_log (
    id TEXT PRIMARY KEY,
    event_type TEXT NOT NULL,
    actor TEXT NOT NULL DEFAULT 'system',
    resource_type TEXT NOT NULL,
    resource_id TEXT NOT NULL,
    detail TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_confidential_audit_created ON confidential_audit_log(created_at DESC);

ALTER TABLE resource_quotas ADD COLUMN max_snp_vms INTEGER;
ALTER TABLE resource_quotas ADD COLUMN max_confidential_vcpu INTEGER;
ALTER TABLE resource_quotas ADD COLUMN max_gpu_confidential_pods INTEGER;
