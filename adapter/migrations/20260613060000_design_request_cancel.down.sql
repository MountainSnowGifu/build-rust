-- Add down migration script here
ALTER TABLE design_requests DROP COLUMN cancelled_at;
ALTER TABLE design_requests DROP COLUMN cancel_reason;
