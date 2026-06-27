use shared::error::{AppError, AppResult};

pub(crate) fn hash(password: &str) -> AppResult<String> {
    bcrypt::hash(password, bcrypt::DEFAULT_COST).map_err(AppError::from)
}

pub(crate) fn verify(password: &str, hash: &str) -> AppResult<bool> {
    match bcrypt::verify(password, hash) {
        Ok(matched) => Ok(matched),
        // 不正な形式のハッシュは一致しないものとして扱う
        Err(bcrypt::BcryptError::InvalidHash(_)) => Ok(false),
        Err(e) => Err(AppError::from(e)),
    }
}
