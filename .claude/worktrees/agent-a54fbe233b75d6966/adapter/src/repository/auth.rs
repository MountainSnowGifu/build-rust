use async_trait::async_trait;
use derive_new::new;
use std::str::FromStr;

use crate::database::ConnectionPool;
use kernel::model::{
    id::UserId,
    role::Role,
    user::User,
    value_object::{Email, UserName},
};
use kernel::repository::auth::AuthRepository;
use shared::error::{AppError, AppResult};

#[derive(new)]
pub struct AuthRepositoryImpl {
    db: ConnectionPool,
}

#[async_trait]
impl AuthRepository for AuthRepositoryImpl {
    async fn verify_user(&self, email: &str, password: &str) -> AppResult<User> {
        let row = sqlx::query!(
            r#"
                SELECT
                    u.user_id,
                    u.name,
                    u.email,
                    u.password_hash,
                    r.name AS role_name
                FROM users AS u
                INNER JOIN roles AS r USING(role_id)
                WHERE u.email = ?
            "#,
            email
        )
        .fetch_optional(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?
        .ok_or(AppError::Unauthorized(
            "メールアドレスまたはパスワードが正しくありません。".into(),
        ))?;

        if !super::password::verify(password, &row.password_hash)? {
            return Err(AppError::Unauthorized(
                "メールアドレスまたはパスワードが正しくありません。".into(),
            ));
        }

        Ok(User {
            id: UserId::from_str(&row.user_id)?,
            name: UserName::new(row.name)?,
            email: Email::new(row.email)?,
            role: Role::from_str(&row.role_name)
                .map_err(|e| AppError::ConversionEntityError(e.to_string()))?,
        })
    }
}
