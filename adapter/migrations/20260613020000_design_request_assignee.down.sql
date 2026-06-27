-- Add down migration script here
ALTER TABLE design_requests DROP COLUMN assignee_user_id;
