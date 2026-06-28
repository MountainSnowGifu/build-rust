use axum::{Json, extract::State, http::StatusCode};
use garde::Validate;
use registry::AppRegistry;

use crate::error::ApiResult;
use crate::extractor::AuthorizedUser;
use crate::model::auth::{LoginRequest, LoginResponse};

/// ログインする
pub async fn login(
    State(registry): State<AppRegistry>,
    Json(req): Json<LoginRequest>,
) -> ApiResult<Json<LoginResponse>> {
    req.validate(&())?;

    let access_token = registry.auth_usecase().login(req.into()).await?;

    Ok(Json(access_token.into()))
}

/// ログアウトする
pub async fn logout(
    AuthorizedUser(_user): AuthorizedUser,
    State(registry): State<AppRegistry>,
) -> ApiResult<StatusCode> {
    registry.auth_usecase().logout().await?;

    Ok(StatusCode::NO_CONTENT)
}
