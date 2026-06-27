-- Add down migration script here
DROP TABLE IF EXISTS design_request_attachments;

DROP TRIGGER IF EXISTS design_requests_updated_at_trigger;
DROP TABLE IF EXISTS design_requests;
