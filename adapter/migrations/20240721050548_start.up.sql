-- Add up migration script here
CREATE TABLE IF NOT EXISTS roles (
  role_id TEXT PRIMARY KEY NOT NULL DEFAULT (LOWER(HEX(RANDOMBLOB(16)))),
  name VARCHAR(255) NOT NULL UNIQUE
);

CREATE TABLE IF NOT EXISTS users (
  user_id TEXT PRIMARY KEY NOT NULL,
  name VARCHAR(255) NOT NULL,
  email VARCHAR(255) NOT NULL UNIQUE,
  password_hash VARCHAR(255) NOT NULL,
  role_id TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),
  updated_at TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),

  FOREIGN KEY (role_id) REFERENCES roles(role_id)
  ON UPDATE CASCADE
  ON DELETE CASCADE
);

-- users テーブルの updated_at を自動更新するためのトリガー
CREATE TRIGGER users_updated_at_trigger
  AFTER UPDATE ON users FOR EACH ROW
  WHEN NEW.updated_at IS OLD.updated_at
  BEGIN
    UPDATE users SET updated_at = STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE user_id = NEW.user_id;
  END;

-- ロールの初期データ
INSERT INTO roles(name)
VALUES ('Admin'), ('User');

-- ログイン機能を持たないため、全操作を実行する固定の管理者ユーザーを登録する
INSERT INTO users(user_id, name, email, password_hash, role_id)
SELECT
  '5b4c96ac-316a-4bee-8e69-cac5eb84ff4c'
  , 'Eleazar Fig'
  , 'eleazar.fig@example.com'
  , 'atodehenkou'
  , role_id
FROM roles WHERE name = 'Admin';


-- books テーブルに蔵書の所有者を表す user_id を追記する
CREATE TABLE IF NOT EXISTS books (
  book_id TEXT PRIMARY KEY NOT NULL,
  title VARCHAR(255) NOT NULL,
  author VARCHAR(255) NOT NULL,
  isbn VARCHAR(255) NOT NULL,
  description VARCHAR(1024) NOT NULL,
  user_id TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),
  updated_at TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),

  FOREIGN KEY (user_id) REFERENCES users(user_id)
  ON UPDATE CASCADE
  ON DELETE CASCADE
);

CREATE TRIGGER books_updated_at_trigger
  AFTER UPDATE ON books FOR EACH ROW
  WHEN NEW.updated_at IS OLD.updated_at
  BEGIN
    UPDATE books SET updated_at = STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now') WHERE book_id = NEW.book_id;
  END;

CREATE TABLE IF NOT EXISTS checkouts (
  checkout_id TEXT PRIMARY KEY NOT NULL,
  book_id TEXT NOT NULL UNIQUE,
  user_id TEXT NOT NULL,
  checked_out_at TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),

  FOREIGN KEY (book_id) REFERENCES books(book_id)
    ON UPDATE CASCADE
    ON DELETE CASCADE,
  FOREIGN KEY (user_id) REFERENCES users(user_id)
    ON UPDATE CASCADE
    ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS returned_checkouts (
  checkout_id TEXT PRIMARY KEY NOT NULL,
  book_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  checked_out_at TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now')),
  returned_at TEXT NOT NULL DEFAULT (STRFTIME('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
