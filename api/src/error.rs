use axum::{Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;
use shared::error::AppError;

/// ドメイン層の `AppError` をHTTPレスポンスに変換するための、APIレイヤー専用のラッパー
pub struct ApiError(pub AppError);

impl From<AppError> for ApiError {
    fn from(value: AppError) -> Self {
        Self(value)
    }
}

impl From<garde::Report> for ApiError {
    fn from(value: garde::Report) -> Self {
        Self(AppError::from(value))
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let error = self.0;
        let (status_code, message) = match error {
            AppError::UnprocessableEntity(ref message) => {
                (StatusCode::UNPROCESSABLE_ENTITY, message.clone())
            }
            AppError::EntityNotFound(ref message) => (StatusCode::NOT_FOUND, message.clone()),
            AppError::Unauthorized(ref message) => (StatusCode::UNAUTHORIZED, message.clone()),
            AppError::Forbidden(ref message) => (StatusCode::FORBIDDEN, message.clone()),
            AppError::ValidationError(_) | AppError::ConvertToUuidError(_) => {
                (StatusCode::BAD_REQUEST, error.to_string())
            }
            e @ (AppError::TransactionError(_)
            | AppError::SpecificOperationError(_)
            | AppError::NoRowsAffectedError(_)
            | AppError::BcryptError(_)
            | AppError::ConversionEntityError(_)) => {
                tracing::error!(
                error.cause_chain = ?e,
                error.message = %e,
                "Unexpected error happened"
                );
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal server error".to_string(),
                )
            }
        };
        (status_code, Json(ErrorBody { error: message })).into_response()
    }
}

/// エラー型が `ApiError` なものを扱える `Result` 型
pub type ApiResult<T> = Result<T, ApiError>;
