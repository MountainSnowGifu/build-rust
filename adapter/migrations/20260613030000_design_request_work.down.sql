-- Add down migration script here
ALTER TABLE design_requests DROP COLUMN work_note;
ALTER TABLE design_requests DROP COLUMN progress_percent;
ALTER TABLE design_requests DROP COLUMN status;
