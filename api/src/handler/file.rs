use axum::{
    Json,
    extract::{Multipart, State},
    http::StatusCode,
};
use kernel::model::file::command::UploadFile;
use registry::AppRegistry;
use shared::error::AppError;

use crate::error::ApiResult;
use crate::extractor::AuthorizedUser;
use crate::model::file::FileResponse;

/// ファイルをアップロードする
pub async fn upload_file(
    AuthorizedUser(_user): AuthorizedUser,
    State(registry): State<AppRegistry>,
    mut multipart: Multipart,
) -> ApiResult<(StatusCode, Json<FileResponse>)> {
    let field = multipart
        .next_field()
        .await
        .map_err(|e| AppError::UnprocessableEntity(e.to_string()))?
        .ok_or(AppError::UnprocessableEntity(
            "file field is required".into(),
        ))?;

    let file_name =
        field
            .file_name()
            .map(ToString::to_string)
            .ok_or(AppError::UnprocessableEntity(
                "file name is required".into(),
            ))?;
    let content_type = field
        .content_type()
        .map(ToString::to_string)
        .unwrap_or_else(|| "application/octet-stream".to_string());
    let data = field
        .bytes()
        .await
        .map_err(|e| AppError::UnprocessableEntity(e.to_string()))?
        .to_vec();

    let file = registry
        .file_usecase()
        .upload(UploadFile {
            file_name,
            content_type,
            data,
        })
        .await?;

    Ok((StatusCode::CREATED, Json(file.into())))
}
