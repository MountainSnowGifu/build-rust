-- Add down migration script here
DROP TABLE IF EXISTS returned_checkouts;
DROP TABLE IF EXISTS checkouts;

DROP TRIGGER IF EXISTS books_updated_at_trigger;
DROP TABLE IF EXISTS books;

DROP TRIGGER IF EXISTS users_updated_at_trigger;
DROP TABLE IF EXISTS users;
DROP TABLE IF EXISTS roles;
