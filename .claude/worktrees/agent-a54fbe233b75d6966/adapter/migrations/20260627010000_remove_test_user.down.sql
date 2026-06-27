INSERT INTO users(user_id, name, email, password_hash, role_id)
SELECT
  'b478ea98-7f72-4f3b-8c2e-8ed9a4c8c2a1'
  , 'Test User'
  , 'test.user@example.com'
  , '$2b$12$IPNGoctyfGdl4kFZ6B5OU.ov5ANqWmP4.9Xr.qvzhypPXKQ29DRd6'
  , role_id
FROM roles WHERE name = 'User';
