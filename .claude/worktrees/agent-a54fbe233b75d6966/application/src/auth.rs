use std::str::FromStr;
use std::sync::Arc;

use chrono::Utc;
use derive_new::new;
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use kernel::model::auth::{AccessToken, AuthenticatedUser, command::Login};
use kernel::model::{id::UserId, role::Role};
use kernel::repository::auth::AuthRepository;
use serde::{Deserialize, Serialize};
use shared::error::{AppError, AppResult};

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    role: String,
    exp: i64,
}

#[derive(new)]
pub struct AuthUseCase {
    auth_repository: Arc<dyn AuthRepository>,
    jwt_secret: String,
    token_ttl_seconds: i64,
}

impl AuthUseCase {
    /// メールアドレスとパスワードでログインし、アクセストークンを発行する
    pub async fn login(&self, event: Login) -> AppResult<AccessToken> {
        let user = self
            .auth_repository
            .verify_user(&event.email, &event.password)
            .await?;

        let exp = Utc::now().timestamp() + self.token_ttl_seconds;
        let claims = Claims {
            sub: user.id.to_string(),
            role: user.role.as_ref().to_string(),
            exp,
        };

        let access_token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
        .map_err(|e| AppError::ConversionEntityError(e.to_string()))?;

        Ok(AccessToken {
            access_token,
            token_type: "Bearer".into(),
            expires_in: self.token_ttl_seconds,
        })
    }

    /// ログアウトする(ステートレスなJWTのため、サーバー側では何も保持しない)
    pub async fn logout(&self) -> AppResult<()> {
        Ok(())
    }

    /// アクセストークンを検証し、認可済みユーザーを返す
    pub fn verify_token(&self, token: &str) -> AppResult<AuthenticatedUser> {
        let unauthorized = || AppError::Unauthorized("認証情報が無効です。".to_string());

        let decoded = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| unauthorized())?;

        let user_id = UserId::from_str(&decoded.claims.sub).map_err(|_| unauthorized())?;
        let role = Role::from_str(&decoded.claims.role).map_err(|_| unauthorized())?;

        Ok(AuthenticatedUser { user_id, role })
    }
}
