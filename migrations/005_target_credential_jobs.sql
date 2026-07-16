ALTER TABLE jobs ADD COLUMN target_credential_id TEXT REFERENCES target_model_access(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_jobs_target_credential_id ON jobs(target_credential_id);
