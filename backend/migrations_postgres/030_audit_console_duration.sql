-- Adds session-duration tracking to audit_log, used by the new console.connected /
-- console.disconnected audit events (VNC/serial/SSH sessions) -- see routes/console.rs.
ALTER TABLE audit_log ADD COLUMN duration_ms INTEGER;
