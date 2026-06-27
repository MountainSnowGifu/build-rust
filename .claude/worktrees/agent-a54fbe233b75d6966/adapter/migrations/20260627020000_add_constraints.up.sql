-- Fix 3: design_workers に users テーブルへの FK を追加
-- Fix 6: progress_percent に CHECK 制約 (0–100) を追加
-- Fix 9: uploaded_by_user_id の ON DELETE を明示的に RESTRICT に設定
-- SQLite は ALTER TABLE での制約追加を未サポートのため、テーブルを再構築する

PRAGMA foreign_keys = OFF;

DROP TRIGGER IF EXISTS design_workers_updated_at_trigger;
DROP TRIGGER IF EXISTS design_requests_updated_at_trigger;

-- 既存データを保持するためリネーム
ALTER TABLE design_request_deliverables RENAME TO design_request_deliverables_old;
ALTER TABLE design_request_attachments  RENAME TO design_request_attachments_old;
ALTER TABLE design_worker_skills        RENAME TO design_worker_skills_old;
ALTER TABLE design_workers              RENAME TO design_workers_old;
ALTER TABLE design_requests             RENAME TO design_requests_old;

-- シードワーカーに対応する users レコードを追加 (Fix 3)
-- パスワードは password1234 のハッシュ（本番では変更すること）
INSERT OR IGNORE INTO users(user_id, name, email, password_hash, role_id)
SELECT
  'usr_01JX8WORKER001', '山田 花子', 'hanako.yamada@design.example.com',
  '$2b$12$NQUSc6WbYnYHr9mfLfS/kOZBjSWJP6/7UqpM1qfgvMRfLliewjkCm',
  role_id
FROM roles WHERE name = 'User';

INSERT OR IGNORE INTO users(user_id, name, email, password_hash, role_id)
SELECT
  'usr_01JX8WORKER002', '佐藤 健', 'ken.sato@design.example.com',
  '$2b$12$NQUSc6WbYnYHr9mfLfS/kOZBjSWJP6/7UqpM1qfgvMRfLliewjkCm',
  role_id
FROM roles WHERE name = 'User';

-- design_workers を users テーブルへの FK 付きで再構築 (Fix 3)
-- assigned_request_count >= 0 の CHECK も追加
CREATE TABLE design_workers (
  user_id                TEXT PRIMARY KEY NOT NULL,
  employee_id            TEXT NOT NULL,
  name                   VARCHAR(255) NOT NULL,
  department             VARCHAR(255) NOT NULL,
  role                   VARCHAR(255) NOT NULL,
  active                 INTEGER NOT NULL DEFAULT TRUE,
  availability           VARCHAR(255) NOT NULL,
  assigned_request_count INTEGER NOT NULL DEFAULT 0 CHECK (assigned_request_count >= 0),
  created_at             TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),
  updated_at             TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),

  FOREIGN KEY (user_id) REFERENCES users(user_id)
    ON UPDATE CASCADE
    ON DELETE RESTRICT
);

INSERT INTO design_workers (
  user_id, employee_id, name, department, role, active,
  availability, assigned_request_count, created_at, updated_at
)
SELECT
  user_id, employee_id, name, department, role, active,
  availability, assigned_request_count, created_at, updated_at
FROM design_workers_old;

DROP TABLE design_workers_old;

CREATE TRIGGER design_workers_updated_at_trigger
  AFTER UPDATE ON design_workers FOR EACH ROW
  WHEN NEW.updated_at IS OLD.updated_at
  BEGIN
    UPDATE design_workers
    SET updated_at = STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')
    WHERE user_id = NEW.user_id;
  END;

-- design_worker_skills を再構築
CREATE TABLE design_worker_skills (
  user_id TEXT NOT NULL,
  skill   VARCHAR(255) NOT NULL,

  PRIMARY KEY (user_id, skill),
  FOREIGN KEY (user_id) REFERENCES design_workers(user_id)
    ON UPDATE CASCADE
    ON DELETE CASCADE
);

INSERT INTO design_worker_skills (user_id, skill)
SELECT user_id, skill FROM design_worker_skills_old;

DROP TABLE design_worker_skills_old;

-- design_requests を progress_percent の CHECK 付きで再構築 (Fix 6)
CREATE TABLE design_requests (
  design_request_id    TEXT PRIMARY KEY NOT NULL,
  requester_user_id    TEXT NOT NULL,
  requester_employee_id TEXT NOT NULL,
  requester_department TEXT NOT NULL,
  requester_name       TEXT NOT NULL,
  requester_email      TEXT NOT NULL,
  requester_extension  TEXT NOT NULL,
  design_type          VARCHAR(255) NOT NULL,
  project_name         VARCHAR(255) NOT NULL,
  purpose              VARCHAR(1024) NOT NULL,
  requirements         VARCHAR(1024) NOT NULL,
  dimensions           VARCHAR(255) NOT NULL,
  budget               VARCHAR(255) NOT NULL,
  preferred_deadline   TEXT,
  notes                VARCHAR(1024) NOT NULL,
  source               VARCHAR(255) NOT NULL,
  submitted_at         TEXT NOT NULL,
  locale               VARCHAR(255) NOT NULL,
  time_zone            VARCHAR(255) NOT NULL,
  created_at           TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),
  updated_at           TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),
  assignee_user_id     TEXT,
  status               TEXT NOT NULL DEFAULT 'NOT_STARTED',
  progress_percent     INTEGER NOT NULL DEFAULT 0 CHECK (progress_percent >= 0 AND progress_percent <= 100),
  work_note            TEXT NOT NULL DEFAULT '',
  cancel_reason        TEXT,
  cancelled_at         TEXT,

  FOREIGN KEY (assignee_user_id) REFERENCES design_workers(user_id)
    ON UPDATE CASCADE
    ON DELETE SET NULL
);

INSERT INTO design_requests (
  design_request_id, requester_user_id, requester_employee_id, requester_department,
  requester_name, requester_email, requester_extension,
  design_type, project_name, purpose, requirements, dimensions, budget,
  preferred_deadline, notes, source, submitted_at, locale, time_zone,
  created_at, updated_at,
  assignee_user_id, status, progress_percent, work_note, cancel_reason, cancelled_at
)
SELECT
  design_request_id, requester_user_id, requester_employee_id, requester_department,
  requester_name, requester_email, requester_extension,
  design_type, project_name, purpose, requirements, dimensions, budget,
  preferred_deadline, notes, source, submitted_at, locale, time_zone,
  created_at, updated_at,
  assignee_user_id, status, progress_percent, work_note, cancel_reason, cancelled_at
FROM design_requests_old;

DROP TABLE design_requests_old;

CREATE TRIGGER design_requests_updated_at_trigger
  AFTER UPDATE ON design_requests FOR EACH ROW
  WHEN NEW.updated_at IS OLD.updated_at
  BEGIN
    UPDATE design_requests
    SET updated_at = STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')
    WHERE design_request_id = NEW.design_request_id;
  END;

-- design_request_attachments を再構築
CREATE TABLE design_request_attachments (
  design_request_id TEXT NOT NULL,
  file_id           TEXT NOT NULL,
  file_name         VARCHAR(255) NOT NULL,
  content_type      VARCHAR(255) NOT NULL,
  size_bytes        INTEGER NOT NULL,
  storage_key       VARCHAR(1024) NOT NULL,

  PRIMARY KEY (design_request_id, file_id),
  FOREIGN KEY (design_request_id) REFERENCES design_requests(design_request_id)
    ON UPDATE CASCADE
    ON DELETE CASCADE
);

INSERT INTO design_request_attachments (
  design_request_id, file_id, file_name, content_type, size_bytes, storage_key
)
SELECT
  design_request_id, file_id, file_name, content_type, size_bytes, storage_key
FROM design_request_attachments_old;

DROP TABLE design_request_attachments_old;

-- design_request_deliverables を ON DELETE RESTRICT 明示で再構築 (Fix 9)
CREATE TABLE design_request_deliverables (
  deliverable_id      TEXT PRIMARY KEY NOT NULL,
  design_request_id   TEXT NOT NULL,
  file_name           VARCHAR(255) NOT NULL,
  content_type        VARCHAR(255) NOT NULL,
  size_bytes          INTEGER NOT NULL,
  storage_key         VARCHAR(1024) NOT NULL,
  uploaded_by_user_id TEXT NOT NULL,
  uploaded_at         TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),

  FOREIGN KEY (design_request_id) REFERENCES design_requests(design_request_id)
    ON UPDATE CASCADE
    ON DELETE CASCADE,
  FOREIGN KEY (uploaded_by_user_id) REFERENCES design_workers(user_id)
    ON UPDATE CASCADE
    ON DELETE RESTRICT
);

INSERT INTO design_request_deliverables (
  deliverable_id, design_request_id, file_name, content_type,
  size_bytes, storage_key, uploaded_by_user_id, uploaded_at
)
SELECT
  deliverable_id, design_request_id, file_name, content_type,
  size_bytes, storage_key, uploaded_by_user_id, uploaded_at
FROM design_request_deliverables_old;

DROP TABLE design_request_deliverables_old;

PRAGMA foreign_keys = ON;
