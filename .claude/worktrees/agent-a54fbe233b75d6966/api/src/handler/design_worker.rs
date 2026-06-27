use axum::{Json, extract::State};
use registry::AppRegistry;

use crate::error::ApiResult;
use crate::extractor::AuthorizedUser;
use crate::model::design_worker::{DesignWorkerResponse, DesignWorkersResponse};

/// 設計担当者の一覧を取得する
pub async fn list_design_workers(
    AuthorizedUser(_user): AuthorizedUser,
    State(registry): State<AppRegistry>,
) -> ApiResult<Json<DesignWorkersResponse>> {
    let items: Vec<DesignWorkerResponse> = registry
        .design_worker_usecase()
        .list()
        .await?
        .into_iter()
        .map(DesignWorkerResponse::from)
        .collect();

    let total = items.len() as i64;

    Ok(Json(DesignWorkersResponse { items, total }))
}
