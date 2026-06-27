-- Add up migration script here
CREATE TABLE IF NOT EXISTS design_workers (
  user_id TEXT PRIMARY KEY NOT NULL,
  employee_id TEXT NOT NULL,
  name VARCHAR(255) NOT NULL,
  department VARCHAR(255) NOT NULL,
  role VARCHAR(255) NOT NULL,
  active INTEGER NOT NULL DEFAULT TRUE,
  availability VARCHAR(255) NOT NULL,
  assigned_request_count INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),
  updated_at TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TRIGGER design_workers_updated_at_trigger
  AFTER UPDATE ON design_workers FOR EACH ROW
  WHEN NEW.updated_at IS OLD.updated_at
  BEGIN
    UPDATE design_workers SET updated_at = STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE user_id = NEW.user_id;
  END;

CREATE TABLE IF NOT EXISTS design_worker_skills (
  user_id TEXT NOT NULL,
  skill VARCHAR(255) NOT NULL,

  PRIMARY KEY (user_id, skill),
  FOREIGN KEY (user_id) REFERENCES design_workers(user_id)
    ON UPDATE CASCADE
    ON DELETE CASCADE
);

-- 初期データ
INSERT INTO design_workers (user_id, employee_id, name, department, role, active, availability, assigned_request_count)
VALUES
  ('usr_01JX8WORKER001', 'EMP-02001', '山田 花子', '設計部', 'DESIGN_WORKER', TRUE, 'AVAILABLE', 2),
  ('usr_01JX8WORKER002', 'EMP-02002', '佐藤 健', '設計部', 'DESIGN_WORKER', TRUE, 'BUSY', 5);

INSERT INTO design_worker_skills (user_id, skill)
VALUES
  ('usr_01JX8WORKER001', '3Dモデル'),
  ('usr_01JX8WORKER001', '3D家具モデル'),
  ('usr_01JX8WORKER002', '3Dモデル');
