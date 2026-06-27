-- テスト用アカウントは本番環境に不要なため削除する
-- 開発時に必要な場合は scripts/seed_dev.sql を手動実行すること
DELETE FROM users WHERE email = 'test.user@example.com';
