use crate::database::sqlite_uuid::SqliteUuid;
use crate::database::{ConnectionPool, model::user::UserRow};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use derive_new::new;
use kernel::model::id::UserId;
use kernel::model::role::Role;
use kernel::model::user::{
    User,
    command::{CreateUser, DeleteUser, UpdateUserPassword, UpdateUserRole},
};
use kernel::repository::user::UserRepository;
use shared::error::{AppError, AppResult};

#[derive(new)]
pub struct UserRepositoryImpl {
    db: ConnectionPool,
}

#[async_trait]
impl UserRepository for UserRepositoryImpl {
    async fn find_current_user(&self, current_user_id: UserId) -> AppResult<Option<User>> {
        let current_user_id = SqliteUuid(current_user_id.raw());
        let row = sqlx::query_as!(
            UserRow,
            r#"
                SELECT
                u.user_id AS "user_id: SqliteUuid",
                u.name,
                u.email,
                r.name as role_name,
                u.created_at AS "created_at: DateTime<Utc>",
                u.updated_at AS "updated_at: DateTime<Utc>"
                FROM users AS u
                INNER JOIN roles AS r USING(role_id)
                WHERE u.user_id = ?
            "#,
            current_user_id
        )
        .fetch_optional(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;
        match row {
            Some(r) => Ok(Some(User::try_from(r)?)),
            None => Ok(None),
        }
    }

    async fn find_all(&self) -> AppResult<Vec<User>> {
        let users = sqlx::query_as!(
            UserRow,
            r#"
                SELECT
                    u.user_id AS "user_id: SqliteUuid",
                    u.name,
                    u.email,
                    r.name as role_name,
                    u.created_at AS "created_at: DateTime<Utc>",
                    u.updated_at AS "updated_at: DateTime<Utc>"
                FROM users AS u
                INNER JOIN roles AS r USING(role_id)
                ORDER BY u.created_at DESC;
            "#
        )
        .fetch_all(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?
        .into_iter()
        .map(User::try_from)
        .collect::<AppResult<Vec<_>>>()?;
        Ok(users)
    }

    async fn create(&self, event: CreateUser) -> AppResult<User> {
        let user_id = UserId::new();
        let hashed_password = super::password::hash(&event.password)?;
        // ユーザーを追加するときは管理者ではなく一般のユーザー権限とする
        let role = Role::User;
        let role_name = role.as_ref();
        let email = event.email.as_str();
        let name = event.name.as_str();
        let user_id_value = SqliteUuid(user_id.raw());
        let res = sqlx::query!(
            r#"
                INSERT INTO users(user_id, name, email, password_hash, role_id)
                SELECT ?, ?, ?, ?, role_id FROM roles WHERE name = ?;
            "#,
            user_id_value,
            name,
            email,
            hashed_password,
            role_name
        )
        .execute(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;
        if res.rows_affected() < 1 {
            return Err(AppError::NoRowsAffectedError(
                "No user has been created".into(),
            ));
        }
        Ok(User {
            id: user_id,
            name: event.name,
            email: event.email,
            role,
        })
    }

    async fn update_password(&self, event: UpdateUserPassword) -> AppResult<()> {
        let mut tx = self.db.begin().await?;
        let user_id_value = SqliteUuid(event.user_id.raw());
        let original_password_hash = sqlx::query!(
            r#"
                SELECT password_hash FROM users WHERE user_id = ?;
            "#,
            user_id_value
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(AppError::SpecificOperationError)?
        .password_hash;
        // 現在のパスワードが正しいかを検証する
        if !super::password::verify(&event.current_password, &original_password_hash)? {
            return Err(AppError::UnprocessableEntity(
                "current password is incorrect".into(),
            ));
        }
        // 新しいパスワードのハッシュに置き換える
        let new_password_hash = super::password::hash(&event.new_password)?;
        let user_id_value = SqliteUuid(event.user_id.raw());
        let res = sqlx::query!(
            r#"
                UPDATE users SET password_hash = ? WHERE user_id = ?;
            "#,
            new_password_hash,
            user_id_value,
        )
        .execute(&mut *tx)
        .await
        .map_err(AppError::SpecificOperationError)?;
        if res.rows_affected() < 1 {
            return Err(AppError::EntityNotFound("Specified user not found".into()));
        }
        tx.commit().await.map_err(AppError::TransactionError)?;
        Ok(())
    }

    async fn update_role(&self, event: UpdateUserRole) -> AppResult<()> {
        let role_name = event.role.as_ref();
        let user_id_value = SqliteUuid(event.user_id.raw());

        // サブクエリで NULL が返った場合に NOT NULL 制約違反で 500 になるのを防ぐため
        // role_id を先に取得し、存在しなければ EntityNotFound を返す
        let role_id: Option<String> = sqlx::query_scalar!(
            r#"SELECT role_id FROM roles WHERE name = ?"#,
            role_name
        )
        .fetch_optional(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        let role_id =
            role_id.ok_or_else(|| AppError::EntityNotFound("specified role not found".into()))?;

        let res = sqlx::query!(
            r#"UPDATE users SET role_id = ? WHERE user_id = ?"#,
            role_id,
            user_id_value
        )
        .execute(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        if res.rows_affected() < 1 {
            return Err(AppError::EntityNotFound("Specified user not found".into()));
        }
        Ok(())
    }

    async fn delete(&self, event: DeleteUser) -> AppResult<()> {
        let user_id_value = SqliteUuid(event.user_id.raw());
        let res = sqlx::query!(
            r#"
                DELETE FROM users
                WHERE user_id = ?
            "#,
            user_id_value
        )
        .execute(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;
        if res.rows_affected() < 1 {
            return Err(AppError::EntityNotFound("Specified user not found".into()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::UserRepositoryImpl;
    use crate::database::ConnectionPool;
    use kernel::{
        model::{
            id::UserId,
            role::Role,
            user::{
                User,
                command::{CreateUser, DeleteUser, UpdateUserPassword, UpdateUserRole},
            },
            value_object::{Email, UserName},
        },
        repository::user::UserRepository,
    };
    use std::str::FromStr;

    #[sqlx::test]
    async fn test_find_current_user(pool: sqlx::SqlitePool) -> anyhow::Result<()> {
        let repo = UserRepositoryImpl::new(ConnectionPool::new(pool.clone()));
        let current_user_id = UserId::from_str("5b4c96ac-316a-4bee-8e69-cac5eb84ff4c")?;
        let me = repo.find_current_user(current_user_id).await?;
        assert!(me.is_some());
        assert_eq!(
            me,
            Some(User {
                id: UserId::from_str("5b4c96ac-316a-4bee-8e69-cac5eb84ff4c")?,
                email: Email::new("eleazar.fig@example.com")?,
                name: UserName::new("Eleazar Fig")?,
                role: Role::Admin,
            })
        );

        Ok(())
    }

    #[sqlx::test]
    async fn test_users(pool: sqlx::SqlitePool) -> anyhow::Result<()> {
        let repo = UserRepositoryImpl::new(ConnectionPool::new(pool.clone()));

        // create
        let event = CreateUser {
            name: UserName::new("Test")?,
            email: Email::new("test@example.com")?,
            password: "dummy".into(),
        };
        let user = repo.create(event).await?;

        {
            // update_password
            let event = UpdateUserPassword {
                user_id: user.id,
                current_password: "dummy".into(),
                new_password: "new_password".into(),
            };
            repo.update_password(event).await?;

            // update_role
            let event = UpdateUserRole {
                user_id: user.id,
                role: Role::Admin,
            };
            repo.update_role(event).await?;
        }

        // find
        let user_found = repo.find_current_user(user.id).await?;
        assert_eq!(user_found.unwrap().id, user.id);

        let users = repo.find_all().await?;
        assert!(!users.is_empty());

        {
            // delete
            let event = DeleteUser { user_id: user.id };
            repo.delete(event).await?;
        }

        let user_deleted = repo.find_current_user(user.id).await?;
        assert!(user_deleted.is_none());

        Ok(())
    }
}
