-- Add up migration script here
ALTER TABLE design_requests ADD COLUMN status TEXT NOT NULL DEFAULT 'NOT_STARTED';
ALTER TABLE design_requests ADD COLUMN progress_percent INTEGER NOT NULL DEFAULT 0;
ALTER TABLE design_requests ADD COLUMN work_note TEXT NOT NULL DEFAULT '';
