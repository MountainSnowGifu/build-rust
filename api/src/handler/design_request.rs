use axum::{
    Json,
    body::Body,
    extract::{Multipart, Path, State},
    http::{HeaderName, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use garde::Validate;
use kernel::model::{
    design_request::command::{DeleteDeliverable, UploadDeliverable},
    id::{DeliverableId, DesignRequestId},
};

const MAX_FILE_SIZE_BYTES: usize = 10 * 1024 * 1024; // 10 MB
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use registry::AppRegistry;
use shared::error::AppError;

use crate::error::ApiResult;
use crate::extractor::{AdminUser, AuthorizedUser};
use crate::model::design_request::{
    CancelDesignRequestRequest, CancelDesignRequestRequestWithId, CancelDesignRequestResponse,
    CreateDesignRequestRequest, CreateDesignRequestRequestWithUserId, DeliverableResponse,
    DesignRequestResponse, DesignRequestsResponse, UpdateAssigneeRequest,
    UpdateAssigneeRequestWithId, UpdateWorkRequest, UpdateWorkRequestWithId, WorkStatusResponse,
};

/// 設計依頼を登録する
pub async fn register_design_request(
    AuthorizedUser(user): AuthorizedUser,
    State(registry): State<AppRegistry>,
    Json(req): Json<CreateDesignRequestRequest>,
) -> ApiResult<(StatusCode, Json<DesignRequestResponse>)> {
    req.validate(&())?;

    let design_request = registry
        .design_request_usecase()
        .register(CreateDesignRequestRequestWithUserId::new(user.user_id, req).try_into()?)
        .await?;

    Ok((StatusCode::CREATED, Json(design_request.into())))
}

/// 設計依頼の一覧を取得する
pub async fn list_design_requests(
    AuthorizedUser(_user): AuthorizedUser,
    State(registry): State<AppRegistry>,
) -> ApiResult<Json<DesignRequestsResponse>> {
    let items = registry
        .design_request_usecase()
        .list()
        .await?
        .into_iter()
        .map(DesignRequestResponse::from)
        .collect();

    Ok(Json(DesignRequestsResponse { items }))
}

/// 認証済みユーザー自身が依頼した設計依頼の一覧を取得する
pub async fn list_my_design_requests(
    AuthorizedUser(user): AuthorizedUser,
    State(registry): State<AppRegistry>,
) -> ApiResult<Json<DesignRequestsResponse>> {
    let items = registry
        .design_request_usecase()
        .list_by_requester(user.user_id)
        .await?
        .into_iter()
        .map(DesignRequestResponse::from)
        .collect();

    Ok(Json(DesignRequestsResponse { items }))
}

/// 設計依頼の担当者を割り当てる（Admin only）
pub async fn update_assignee(
    AdminUser(_user): AdminUser,
    Path(design_request_id): Path<DesignRequestId>,
    State(registry): State<AppRegistry>,
    Json(req): Json<UpdateAssigneeRequest>,
) -> ApiResult<StatusCode> {
    req.validate(&())?;

    registry
        .design_request_usecase()
        .assign(UpdateAssigneeRequestWithId::new(design_request_id, req).try_into()?)
        .await?;

    Ok(StatusCode::OK)
}

/// 設計依頼の進捗・作業内容を更新する（Admin only）
pub async fn update_work(
    AdminUser(_user): AdminUser,
    Path(design_request_id): Path<DesignRequestId>,
    State(registry): State<AppRegistry>,
    Json(req): Json<UpdateWorkRequest>,
) -> ApiResult<Json<WorkStatusResponse>> {
    req.validate(&())?;

    let work_status = registry
        .design_request_usecase()
        .update_work(UpdateWorkRequestWithId::new(design_request_id, req).try_into()?)
        .await?;

    Ok(Json(work_status.into()))
}

/// 設計依頼を取得する
pub async fn show_design_request(
    AuthorizedUser(_user): AuthorizedUser,
    Path(design_request_id): Path<DesignRequestId>,
    State(registry): State<AppRegistry>,
) -> ApiResult<Json<DesignRequestResponse>> {
    let design_request = registry
        .design_request_usecase()
        .get(design_request_id)
        .await?;

    Ok(Json(design_request.into()))
}

/// 設計依頼の添付ファイルをダウンロードする
pub async fn download_attachment(
    AuthorizedUser(_user): AuthorizedUser,
    Path((design_request_id, file_id)): Path<(DesignRequestId, String)>,
    State(registry): State<AppRegistry>,
) -> ApiResult<Response> {
    let attachment = registry
        .design_request_usecase()
        .download_attachment(design_request_id, file_id)
        .await?;

    Ok(build_file_response(
        &registry,
        &attachment.file_name,
        &attachment.content_type,
        &attachment.storage_key,
    )
    .await?)
}

/// 設計依頼の成果物をダウンロードする
pub async fn download_deliverable(
    AuthorizedUser(_user): AuthorizedUser,
    Path((design_request_id, deliverable_id)): Path<(DesignRequestId, DeliverableId)>,
    State(registry): State<AppRegistry>,
) -> ApiResult<Response> {
    let deliverable = registry
        .design_request_usecase()
        .download_deliverable(design_request_id, deliverable_id)
        .await?;

    Ok(build_file_response(
        &registry,
        &deliverable.file_name,
        &deliverable.content_type,
        &deliverable.storage_key,
    )
    .await?)
}

/// NGINX_ACCEL_REDIRECT_BASE が設定されていれば X-Accel-Redirect でレスポンスを返す。
/// 未設定の場合はファイルを直接読み込んで返す（開発環境向けフォールバック）。
async fn build_file_response(
    registry: &AppRegistry,
    file_name: &str,
    content_type: &str,
    storage_key: &str,
) -> ApiResult<Response> {
    use shared::error::AppError;

    let encoded_name = utf8_percent_encode(file_name, NON_ALPHANUMERIC).to_string();
    let disposition = format!("attachment; filename*=UTF-8''{encoded_name}");

    if let Some(base) = registry.nginx_accel_redirect_base() {
        let internal_path = format!("{base}/{storage_key}");
        let mut response = Response::new(Body::empty());
        *response.status_mut() = StatusCode::OK;
        let headers = response.headers_mut();
        headers.insert(header::CONTENT_TYPE, HeaderValue::from_str(content_type).unwrap_or(HeaderValue::from_static("application/octet-stream")));
        headers.insert(header::CONTENT_DISPOSITION, HeaderValue::from_str(&disposition).unwrap_or(HeaderValue::from_static("attachment")));
        headers.insert(
            HeaderName::from_static("x-accel-redirect"),
            HeaderValue::from_str(&internal_path)
                .map_err(|e| AppError::ConversionEntityError(e.to_string()))?,
        );
        Ok(response)
    } else {
        // 開発環境用フォールバック: ファイルを直接読み込んで返す
        let data = tokio::fs::read(storage_key).await.map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                AppError::EntityNotFound("file not found in storage".into())
            } else {
                AppError::ConversionEntityError(e.to_string())
            }
        })?;

        Ok((
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, content_type.to_string()),
                (header::CONTENT_DISPOSITION, disposition),
            ],
            Body::from(data),
        )
            .into_response())
    }
}

/// 設計依頼に成果物をアップロードする（Admin only）
pub async fn upload_deliverable(
    AdminUser(_user): AdminUser,
    Path(design_request_id): Path<DesignRequestId>,
    State(registry): State<AppRegistry>,
    mut multipart: Multipart,
) -> ApiResult<(StatusCode, Json<DeliverableResponse>)> {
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

    if data.len() > MAX_FILE_SIZE_BYTES {
        return Err(AppError::UnprocessableEntity(
            "file size exceeds 10 MB limit".into(),
        )
        .into());
    }

    let deliverable = registry
        .design_request_usecase()
        .upload_deliverable(UploadDeliverable {
            design_request_id,
            file_name,
            content_type,
            data,
        })
        .await?;

    Ok((StatusCode::CREATED, Json(deliverable.into())))
}

/// 設計依頼をキャンセルする（Admin only）
pub async fn cancel_design_request(
    AdminUser(_user): AdminUser,
    Path(design_request_id): Path<DesignRequestId>,
    State(registry): State<AppRegistry>,
    Json(req): Json<CancelDesignRequestRequest>,
) -> ApiResult<Json<CancelDesignRequestResponse>> {
    req.validate(&())?;

    let cancel_info = registry
        .design_request_usecase()
        .cancel(CancelDesignRequestRequestWithId::new(design_request_id, req).into())
        .await?;

    Ok(Json(cancel_info.into()))
}

/// 設計依頼を削除する（Admin only）
pub async fn delete_design_request(
    AdminUser(_user): AdminUser,
    Path(design_request_id): Path<DesignRequestId>,
    State(registry): State<AppRegistry>,
) -> ApiResult<StatusCode> {
    registry
        .design_request_usecase()
        .delete(design_request_id)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// 設計依頼の成果物を削除する（Admin only）
pub async fn delete_deliverable(
    AdminUser(_user): AdminUser,
    Path((design_request_id, deliverable_id)): Path<(DesignRequestId, DeliverableId)>,
    State(registry): State<AppRegistry>,
) -> ApiResult<StatusCode> {
    registry
        .design_request_usecase()
        .delete_deliverable(DeleteDeliverable {
            design_request_id,
            deliverable_id,
        })
        .await?;

    Ok(StatusCode::NO_CONTENT)
}
