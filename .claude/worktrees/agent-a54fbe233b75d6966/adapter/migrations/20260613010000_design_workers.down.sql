-- Add down migration script here
DROP TABLE IF EXISTS design_worker_skills;

DROP TRIGGER IF EXISTS design_workers_updated_at_trigger;
DROP TABLE IF EXISTS design_workers;
