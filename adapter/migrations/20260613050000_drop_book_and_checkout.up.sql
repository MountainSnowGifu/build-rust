-- Add up migration script here
DROP TABLE IF EXISTS returned_checkouts;
DROP TABLE IF EXISTS checkouts;

DROP TRIGGER IF EXISTS books_updated_at_trigger;
DROP TABLE IF EXISTS books;
