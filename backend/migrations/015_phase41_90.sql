-- Phases 41–90: IDS events + capacity reservations

CREATE TABLE IF NOT EXISTS security_ids_events (
    id TEXT PRIMARY KEY,
    source TEXT NOT NULL DEFAULT 'falco',
    severity TEXT NOT NULL DEFAULT 'info',
    rule TEXT NOT NULL,
    message TEXT NOT NULL DEFAULT '',
    namespace TEXT,
    workload TEXT,
    received_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS capacity_reservations (
    id TEXT PRIMARY KEY,
    namespace TEXT NOT NULL,
    cpu_cores INTEGER NOT NULL DEFAULT 1,
    memory_gi INTEGER NOT NULL DEFAULT 4,
    ttl_hours INTEGER NOT NULL DEFAULT 24,
    status TEXT NOT NULL DEFAULT 'active',
    reserved_by TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_ids_events_received ON security_ids_events(received_at DESC);
CREATE INDEX IF NOT EXISTS idx_capacity_reservations_ns ON capacity_reservations(namespace);
