-- Optional cluster binding for scheduled snapshots
ALTER TABLE snapshot_schedules ADD COLUMN cluster_id TEXT;
