-- Add up migration script here
ALTER TABLE design_requests ADD COLUMN cancel_reason TEXT;
ALTER TABLE design_requests ADD COLUMN cancelled_at TEXT;
