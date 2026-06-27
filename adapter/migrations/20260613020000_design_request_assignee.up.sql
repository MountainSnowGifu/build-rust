-- Add up migration script here
ALTER TABLE design_requests ADD COLUMN assignee_user_id TEXT
  REFERENCES design_workers(user_id)
  ON UPDATE CASCADE
  ON DELETE SET NULL;
