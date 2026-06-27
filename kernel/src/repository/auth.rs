use async_trait::async_trait;
use shared::error::AppResult;

use crate::model::user::User;

#[mockall::automock]
#[async_trait]
pub trait AuthRepository: Send + Sync {
    /// メールアドレスとパスワードを検証し、認証に成功したユーザーを返す
    async fn verify_user(&self, email: &str, password: &str) -> AppResult<User>;
}
