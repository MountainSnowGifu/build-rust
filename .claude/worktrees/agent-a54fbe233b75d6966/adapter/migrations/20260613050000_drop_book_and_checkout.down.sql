-- Add down migration script here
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
