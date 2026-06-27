use crate::database::sqlite_uuid::SqliteUuid;
use kernel::model::{
    id::UserId,
    role::Role,
    user::User,
    value_object::{Email, UserName},
};
use shared::error::AppError;
use sqlx::types::chrono::{DateTime, Utc};
use std::str::FromStr;

pub(crate) struct UserRow {
    pub(crate) user_id: SqliteUuid,
    pub name: String,
    pub email: String,
    pub role_name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TryFrom<UserRow> for User {
    type Error = AppError;
    fn try_from(value: UserRow) -> Result<Self, Self::Error> {
        let UserRow {
            user_id,
            name,
            email,
            role_name,
            ..
        } = value;
        Ok(User {
            id: UserId::from(user_id.0),
            name: UserName::new(name)?,
            email: Email::new(email)?,
            role: Role::from_str(role_name.as_str())
                .map_err(|e| AppError::ConversionEntityError(e.to_string()))?,
        })
    }
}
