-- Postgres only: the SQLite schema already has these.
-- Backup codes table (SQLite migration 011 had no Postgres counterpart) and an
-- integer mfa_enabled, which is what the queries read and write.

CREATE TABLE IF NOT EXISTS mfa_backup_codes (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    code_hash TEXT NOT NULL,
    used_at TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_mfa_backup_codes_user ON mfa_backup_codes(user_id);

ALTER TABLE users ALTER COLUMN mfa_enabled DROP DEFAULT;
ALTER TABLE users ALTER COLUMN mfa_enabled TYPE INTEGER USING (CASE WHEN mfa_enabled THEN 1 ELSE 0 END);
ALTER TABLE users ALTER COLUMN mfa_enabled SET DEFAULT 0;

-- The queries bind and read timestamps as RFC 3339 text.
ALTER TABLE auth_sessions
    ALTER COLUMN created_at DROP DEFAULT,
    ALTER COLUMN created_at TYPE TEXT,
    ALTER COLUMN expires_at TYPE TEXT,
    ALTER COLUMN revoked_at TYPE TEXT,
    ALTER COLUMN last_used_at TYPE TEXT;
ALTER TABLE custom_roles
    ALTER COLUMN created_at DROP DEFAULT,
    ALTER COLUMN created_at TYPE TEXT,
    ALTER COLUMN updated_at DROP DEFAULT,
    ALTER COLUMN updated_at TYPE TEXT;
ALTER TABLE audit_log ALTER COLUMN duration_ms TYPE BIGINT;
