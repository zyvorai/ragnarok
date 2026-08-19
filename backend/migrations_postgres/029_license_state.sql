-- Tracks the first-run timestamp backing the keyless 30-day trial (see src/licensing.rs).
-- Single row (id = 1), created lazily on first license check.
CREATE TABLE IF NOT EXISTS license_state (
    id INTEGER PRIMARY KEY,
    first_seen_at TEXT NOT NULL
);
