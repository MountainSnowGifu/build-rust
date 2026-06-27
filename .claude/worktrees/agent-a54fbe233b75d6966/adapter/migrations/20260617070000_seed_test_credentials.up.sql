-- 初期管理者ユーザーのパスワードハッシュをテスト用パスワード（password1234）のものに更新する
UPDATE users
SET password_hash = '$2b$12$NQUSc6WbYnYHr9mfLfS/kOZBjSWJP6/7UqpM1qfgvMRfLliewjkCm'
WHERE user_id = '5b4c96ac-316a-4bee-8e69-cac5eb84ff4c';

-- 一般ユーザー（Role::User）のテストアカウントを登録する（テスト用パスワード: password1234）
INSERT INTO users(user_id, name, email, password_hash, role_id)
SELECT
  'b478ea98-7f72-4f3b-8c2e-8ed9a4c8c2a1'
  , 'Test User'
  , 'test.user@example.com'
  , '$2b$12$IPNGoctyfGdl4kFZ6B5OU.ov5ANqWmP4.9Xr.qvzhypPXKQ29DRd6'
  , role_id
FROM roles WHERE name = 'User';
