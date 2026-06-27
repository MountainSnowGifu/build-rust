-- Add up migration script here
CREATE TABLE IF NOT EXISTS design_requests (
  design_request_id TEXT PRIMARY KEY NOT NULL,
  requester_user_id TEXT NOT NULL,
  requester_employee_id TEXT NOT NULL,
  requester_department TEXT NOT NULL,
  requester_name TEXT NOT NULL,
  requester_email TEXT NOT NULL,
  requester_extension TEXT NOT NULL,
  design_type VARCHAR(255) NOT NULL,
  project_name VARCHAR(255) NOT NULL,
  purpose VARCHAR(1024) NOT NULL,
  requirements VARCHAR(1024) NOT NULL,
  dimensions VARCHAR(255) NOT NULL,
  budget VARCHAR(255) NOT NULL,
  preferred_deadline TEXT,
  notes VARCHAR(1024) NOT NULL,
  source VARCHAR(255) NOT NULL,
  submitted_at TEXT NOT NULL,
  locale VARCHAR(255) NOT NULL,
  time_zone VARCHAR(255) NOT NULL,
  created_at TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),
  updated_at TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TRIGGER design_requests_updated_at_trigger
  AFTER UPDATE ON design_requests FOR EACH ROW
  WHEN NEW.updated_at IS OLD.updated_at
  BEGIN
    UPDATE design_requests SET updated_at = STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE design_request_id = NEW.design_request_id;
  END;

CREATE TABLE IF NOT EXISTS design_request_attachments (
  design_request_id TEXT NOT NULL,
  file_id TEXT NOT NULL,
  file_name VARCHAR(255) NOT NULL,
  content_type VARCHAR(255) NOT NULL,
  size_bytes INTEGER NOT NULL,
  storage_key VARCHAR(1024) NOT NULL,

  PRIMARY KEY (design_request_id, file_id),
  FOREIGN KEY (design_request_id) REFERENCES design_requests(design_request_id)
    ON UPDATE CASCADE
    ON DELETE CASCADE
);
