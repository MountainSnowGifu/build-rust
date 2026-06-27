use async_trait::async_trait;
use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use kernel::model::auth::AuthenticatedUser;
use registry::AppRegistry;
use shared::error::AppError;

use crate::error::ApiError;

/// `Authorization: Bearer <token>` ヘッダーのJWTを検証し、認可済みユーザーを取得する Extractor
pub struct AuthorizedUser(pub AuthenticatedUser);

#[async_trait]
impl FromRequestParts<AppRegistry> for AuthorizedUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppRegistry,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or_else(|| AppError::Unauthorized("認証情報がありません。".to_string()))?;

        let user = state.auth_usecase().verify_token(token)?;

        Ok(AuthorizedUser(user))
    }
}

/// `AuthorizedUser` のうち、Adminロールを持つユーザーのみを通す Extractor
pub struct AdminUser(pub AuthenticatedUser);

#[async_trait]
impl FromRequestParts<AppRegistry> for AdminUser {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppRegistry,
    ) -> Result<Self, Self::Rejection> {
        let AuthorizedUser(user) = AuthorizedUser::from_request_parts(parts, state).await?;

        if !user.role.is_admin() {
            return Err(AppError::Forbidden("許可されていない操作です。".to_string()).into());
        }

        Ok(AdminUser(user))
    }
}
