DELETE FROM users WHERE email = 'test.user@example.com';

UPDATE users
SET password_hash = 'atodehenkou'
WHERE user_id = '5b4c96ac-316a-4bee-8e69-cac5eb84ff4c';
