use crate::extractor::{AdminUser, AuthorizedUser};
use crate::model::user::{
    CreateUserRequest, UpdateUserPasswordRequest, UpdateUserPasswordRequestWithUserId,
    UpdateUserRoleRequest, UpdateUserRoleRequestWithUserId, UserResponse, UsersResponse,
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use garde::Validate;
use kernel::model::{id::UserId, user::command::DeleteUser};
use registry::AppRegistry;

use crate::error::ApiResult;

/// ユーザーを追加する（Admin only）
pub async fn register_user(
    AdminUser(_user): AdminUser,
    State(registry): State<AppRegistry>,
    Json(req): Json<CreateUserRequest>,
) -> ApiResult<Json<UserResponse>> {
    req.validate(&())?;

    let registered_user = registry.user_usecase().register(req.try_into()?).await?;

    Ok(Json(registered_user.into()))
}

/// ユーザーの一覧を取得する（Admin only）
pub async fn list_users(
    AdminUser(_user): AdminUser,
    State(registry): State<AppRegistry>,
) -> ApiResult<Json<UsersResponse>> {
    let items = registry
        .user_usecase()
        .list()
        .await?
        .into_iter()
        .map(UserResponse::from)
        .collect();

    Ok(Json(UsersResponse { items }))
}

/// ユーザーを削除する（Admin only）
pub async fn delete_user(
    AdminUser(_user): AdminUser,
    Path(user_id): Path<UserId>,
    State(registry): State<AppRegistry>,
) -> ApiResult<StatusCode> {
    registry
        .user_usecase()
        .delete(DeleteUser { user_id })
        .await?;

    Ok(StatusCode::OK)
}

/// ユーザーのロールを変更する（Admin only）
pub async fn change_role(
    AdminUser(_user): AdminUser,
    Path(user_id): Path<UserId>,
    State(registry): State<AppRegistry>,
    Json(req): Json<UpdateUserRoleRequest>,
) -> ApiResult<StatusCode> {
    registry
        .user_usecase()
        .change_role(UpdateUserRoleRequestWithUserId::new(user_id, req).into())
        .await?;

    Ok(StatusCode::OK)
}

/// 認証済みユーザー自身の情報を取得する
pub async fn get_current_user(
    AuthorizedUser(user): AuthorizedUser,
    State(registry): State<AppRegistry>,
) -> ApiResult<Json<UserResponse>> {
    let current_user = registry
        .user_usecase()
        .get_current_user(user.user_id)
        .await?;

    Ok(Json(UserResponse::from(current_user)))
}

/// 認証済みユーザー自身のパスワードを変更する
pub async fn change_password(
    AuthorizedUser(user): AuthorizedUser,
    State(registry): State<AppRegistry>,
    Json(req): Json<UpdateUserPasswordRequest>,
) -> ApiResult<StatusCode> {
    req.validate(&())?;

    registry
        .user_usecase()
        .change_password(UpdateUserPasswordRequestWithUserId::new(user.user_id, req).into())
        .await?;

    Ok(StatusCode::OK)
}
