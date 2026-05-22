ALTER TABLE backup_policies ADD COLUMN IF NOT EXISTS velero_schedule_name TEXT;
ALTER TABLE gitops_repositories ADD COLUMN IF NOT EXISTS auth_token TEXT;
