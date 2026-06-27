use std::sync::Arc;

use derive_new::new;
use kernel::model::{
    id::UserId,
    user::{
        User,
        command::{CreateUser, DeleteUser, UpdateUserPassword, UpdateUserRole},
    },
};
use kernel::repository::user::UserRepository;
use shared::error::{AppError, AppResult};

#[derive(new)]
pub struct UserUseCase {
    user_repository: Arc<dyn UserRepository>,
}

impl UserUseCase {
    /// ユーザーを登録する
    pub async fn register(&self, event: CreateUser) -> AppResult<User> {
        self.user_repository.create(event).await
    }

    /// ユーザーの一覧を取得する
    pub async fn list(&self) -> AppResult<Vec<User>> {
        self.user_repository.find_all().await
    }

    /// ユーザーを削除する
    pub async fn delete(&self, event: DeleteUser) -> AppResult<()> {
        self.user_repository.delete(event).await
    }

    /// ユーザーのロールを変更する
    pub async fn change_role(&self, event: UpdateUserRole) -> AppResult<()> {
        self.user_repository.update_role(event).await
    }

    /// 現在のユーザー情報を取得する
    pub async fn get_current_user(&self, current_user_id: UserId) -> AppResult<User> {
        self.user_repository
            .find_current_user(current_user_id)
            .await?
            .ok_or(AppError::EntityNotFound("admin user not found".into()))
    }

    /// 現在のユーザーのパスワードを変更する
    pub async fn change_password(&self, event: UpdateUserPassword) -> AppResult<()> {
        self.user_repository.update_password(event).await
    }
}
