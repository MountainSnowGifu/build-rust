-- Add up migration script here
CREATE TABLE IF NOT EXISTS design_request_deliverables (
  deliverable_id TEXT PRIMARY KEY NOT NULL,
  design_request_id TEXT NOT NULL,
  file_name VARCHAR(255) NOT NULL,
  content_type VARCHAR(255) NOT NULL,
  size_bytes INTEGER NOT NULL,
  storage_key VARCHAR(1024) NOT NULL,
  uploaded_by_user_id TEXT NOT NULL,
  uploaded_at TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),

  FOREIGN KEY (design_request_id) REFERENCES design_requests(design_request_id)
    ON UPDATE CASCADE
    ON DELETE CASCADE,
  FOREIGN KEY (uploaded_by_user_id) REFERENCES design_workers(user_id)
    ON UPDATE CASCADE
);
