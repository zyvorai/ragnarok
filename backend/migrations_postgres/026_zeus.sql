-- Zeus AI assistant: providers, models, sessions, actions, memory.

CREATE TABLE IF NOT EXISTS zeus_providers (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    kind TEXT NOT NULL,
    endpoint TEXT,
    api_key_enc TEXT,
    org_id TEXT,
    deployment_name TEXT,
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    created_by TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS zeus_models (
    id TEXT PRIMARY KEY,
    provider_id TEXT NOT NULL REFERENCES zeus_providers(id) ON DELETE CASCADE,
    model_name TEXT NOT NULL,
    display_name TEXT NOT NULL,
    capabilities_json TEXT NOT NULL DEFAULT '[]',
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    is_default BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_zeus_models_provider ON zeus_models(provider_id);

CREATE TABLE IF NOT EXISTS zeus_agent_routes (
    agent_id TEXT PRIMARY KEY,
    preferred_provider_id TEXT,
    preferred_model_id TEXT,
    fallback_json TEXT NOT NULL DEFAULT '[]',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS zeus_sessions (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    agent_id TEXT NOT NULL DEFAULT 'auto',
    context_json TEXT NOT NULL DEFAULT '{}',
    scope_json TEXT NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_zeus_sessions_user ON zeus_sessions(user_id);

CREATE TABLE IF NOT EXISTS zeus_messages (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES zeus_sessions(id) ON DELETE CASCADE,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    response_json TEXT,
    agent_id TEXT,
    provider_id TEXT,
    model_id TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_zeus_messages_session ON zeus_messages(session_id);

CREATE TABLE IF NOT EXISTS zeus_actions (
    id TEXT PRIMARY KEY,
    session_id TEXT REFERENCES zeus_sessions(id) ON DELETE SET NULL,
    user_id TEXT NOT NULL,
    action_type TEXT NOT NULL,
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    payload_json TEXT NOT NULL DEFAULT '{}',
    rollback_safety TEXT NOT NULL DEFAULT 'medium_risk',
    status TEXT NOT NULL DEFAULT 'pending',
    approved_by TEXT,
    executed_at TIMESTAMPTZ,
    audit_json TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_zeus_actions_user_status ON zeus_actions(user_id, status);

CREATE TABLE IF NOT EXISTS zeus_memory_entries (
    id TEXT PRIMARY KEY,
    scope TEXT NOT NULL,
    scope_id TEXT NOT NULL,
    key TEXT NOT NULL,
    value_json TEXT NOT NULL,
    ttl_seconds INTEGER,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_zeus_memory_scope ON zeus_memory_entries(scope, scope_id);
