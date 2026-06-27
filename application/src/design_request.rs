use std::str::FromStr;
use std::sync::Arc;

use derive_new::new;
use kernel::model::{
    design_request::{
        AttachmentContent, CancelInfo, Deliverable, DesignRequest, DesignRequestStatus, WorkStatus,
        command::{
            CancelDesignRequest, CreateDesignRequest, DeleteDeliverable, SaveDeliverable,
            UpdateAssignee, UpdateWork, UploadDeliverable,
        },
    },
    id::{DeliverableId, DesignRequestId, FileId, UserId},
};
use kernel::repository::design_request::DesignRequestRepository;
use kernel::repository::design_worker::DesignWorkerRepository;
use kernel::repository::file::FileRepository;
use shared::error::{AppError, AppResult};

#[derive(new)]
pub struct DesignRequestUseCase {
    design_request_repository: Arc<dyn DesignRequestRepository>,
    design_worker_repository: Arc<dyn DesignWorkerRepository>,
    file_repository: Arc<dyn FileRepository>,
}

impl DesignRequestUseCase {
    /// 設計依頼を登録する (Medium 8: create が DesignRequest を直接返すため find_by_id 不要)
    pub async fn register(&self, event: CreateDesignRequest) -> AppResult<DesignRequest> {
        self.design_request_repository.create(event).await
    }

    /// 設計依頼の一覧を取得する
    pub async fn list(&self) -> AppResult<Vec<DesignRequest>> {
        self.design_request_repository.find_all().await
    }

    /// 依頼者(ログインユーザー)が依頼した設計依頼の一覧を取得する
    pub async fn list_by_requester(
        &self,
        requester_user_id: UserId,
    ) -> AppResult<Vec<DesignRequest>> {
        self.design_request_repository
            .find_by_requester_user_id(&requester_user_id)
            .await
    }

    /// 設計依頼を取得する
    pub async fn get(&self, design_request_id: DesignRequestId) -> AppResult<DesignRequest> {
        self.design_request_repository
            .find_by_id(design_request_id)
            .await?
            .ok_or(AppError::EntityNotFound("not found".into()))
    }

    /// 設計依頼の担当者を割り当てる (Critical 1: カウント更新はここで行う)
    pub async fn assign(&self, event: UpdateAssignee) -> AppResult<()> {
        // 現在の担当者を取得するために find_by_id を先に呼ぶ
        let design_request = self
            .design_request_repository
            .find_by_id(event.design_request_id)
            .await?
            .ok_or(AppError::EntityNotFound(
                "specified design request not found".into(),
            ))?;

        let previous_assignee = design_request.assignee_user_id().cloned();
        let new_assignee_id = event.assignee_user_id.clone();

        // DB 更新 (Critical 2: リポジトリはDB操作のみ)
        self.design_request_repository
            .update_assignee(event)
            .await?;

        // 担当者カウントを更新 (Critical 1: 集約境界をまたぐ更新はアプリ層で)
        if previous_assignee.as_ref() != Some(&new_assignee_id) {
            if let Some(prev) = previous_assignee {
                self.design_worker_repository
                    .decrement_assigned_count(prev)
                    .await?;
            }
            self.design_worker_repository
                .increment_assigned_count(new_assignee_id)
                .await?;
        }

        Ok(())
    }

    /// 設計依頼の進捗・作業内容を更新する (Critical 1: Completed への遷移時にカウント更新)
    pub async fn update_work(&self, event: UpdateWork) -> AppResult<WorkStatus> {
        // 現在の状態を取得
        let design_request = self
            .design_request_repository
            .find_by_id(event.design_request_id)
            .await?
            .ok_or(AppError::EntityNotFound(
                "specified design request not found".into(),
            ))?;

        let prev_status = design_request.status();
        let assignee = design_request.assignee_user_id().cloned();
        let new_status = event.status;

        let work_status = self.design_request_repository.update_work(event).await?;

        // Completed への遷移時に担当者カウントをデクリメント (Critical 1)
        let became_completed = new_status == DesignRequestStatus::Completed
            && prev_status != DesignRequestStatus::Completed;
        if became_completed {
            if let Some(assignee_id) = assignee {
                self.design_worker_repository
                    .decrement_assigned_count(assignee_id)
                    .await?;
            }
        }

        Ok(work_status)
    }

    /// 設計依頼に成果物をアップロードする
    /// (Critical 2: ドメインロジックをアプリ層へ, High 5: ファイルI/Oを FileRepository へ)
    pub async fn upload_deliverable(&self, event: UploadDeliverable) -> AppResult<Deliverable> {
        let UploadDeliverable {
            design_request_id,
            file_name,
            content_type,
            data,
        } = event;

        // ドメインロジック: 担当者を確認 (Critical 2)
        let design_request = self
            .design_request_repository
            .find_by_id(design_request_id)
            .await?
            .ok_or(AppError::EntityNotFound(
                "specified design request not found".into(),
            ))?;
        let assignee_user_id = design_request.ensure_assignee_for_upload()?;

        // ファイル保存 (High 5: FileRepository 経由)
        let deliverable_id = kernel::model::id::DeliverableId::new();
        let size_bytes = data.len() as i64;
        let storage_key = format!("data/deliverables/{deliverable_id}_{file_name}");

        self.file_repository
            .save(storage_key.clone(), data)
            .await?;

        // DB 保存
        let deliverable = self
            .design_request_repository
            .save_deliverable(SaveDeliverable {
                deliverable_id,
                design_request_id,
                file_name,
                content_type,
                size_bytes,
                storage_key,
                assignee_user_id,
            })
            .await?;

        Ok(deliverable)
    }

    /// 設計依頼の成果物を削除する (High 5: ファイル削除を FileRepository 経由に)
    pub async fn delete_deliverable(&self, event: DeleteDeliverable) -> AppResult<()> {
        // DB 削除 (storage_key を返す)
        let storage_key = self
            .design_request_repository
            .delete_deliverable(event)
            .await?;

        // ファイル削除 (High 5)
        if let Some(key) = storage_key {
            self.file_repository.delete(key).await?;
        }

        Ok(())
    }

    /// 設計依頼をキャンセルする
    /// (Critical 2: ドメインロジックをアプリ層へ, Critical 1: カウント更新もアプリ層で)
    pub async fn cancel(&self, event: CancelDesignRequest) -> AppResult<CancelInfo> {
        let CancelDesignRequest {
            design_request_id,
            reason,
        } = event;

        // ドメインロジック (Critical 2)
        let design_request = self
            .design_request_repository
            .find_by_id(design_request_id)
            .await?
            .ok_or(AppError::EntityNotFound(
                "specified design request not found".into(),
            ))?;

        let cancel_info = design_request.cancel()?;

        // DB 保存
        self.design_request_repository
            .save_cancel(
                design_request_id,
                reason,
                cancel_info.status,
                cancel_info.cancelled_at,
            )
            .await?;

        // Completed 以外からキャンセルの場合、担当者カウントをデクリメント (Critical 1)
        // Completed 状態への遷移時に update_work が既にカウントをデクリメントしているため、
        // Completed からキャンセルする場合は二重デクリメントを防ぐためスキップする。
        if design_request.status() != DesignRequestStatus::Completed {
            if let Some(assignee_id) = design_request.assignee_user_id().cloned() {
                self.design_worker_repository
                    .decrement_assigned_count(assignee_id)
                    .await?;
            }
        }

        Ok(cancel_info)
    }

    /// 設計依頼を削除する (Critical 2: ドメインロジックをアプリ層へ, Critical 1: カウント更新も)
    pub async fn delete(&self, design_request_id: DesignRequestId) -> AppResult<()> {
        // ドメインロジック: 削除可能性を検証 (Critical 2)
        let design_request = self
            .design_request_repository
            .find_by_id(design_request_id)
            .await?
            .ok_or(AppError::EntityNotFound(
                "specified design request not found".into(),
            ))?;

        design_request.ensure_deletable()?;

        let assignee = design_request.assignee_user_id().cloned();

        // DB 削除
        self.design_request_repository
            .delete(design_request_id)
            .await?;

        // 担当者カウントをデクリメント (Critical 1)
        if let Some(assignee_id) = assignee {
            self.design_worker_repository
                .decrement_assigned_count(assignee_id)
                .await?;
        }

        Ok(())
    }

    /// 設計依頼の添付ファイルをダウンロードする (Medium 9: file_id を FileId 型に変換)
    pub async fn download_attachment(
        &self,
        design_request_id: DesignRequestId,
        file_id: String,
    ) -> AppResult<AttachmentContent> {
        let file_id = FileId::from_str(&file_id)
            .map_err(|_| AppError::UnprocessableEntity("invalid file_id format".into()))?;
        self.design_request_repository
            .download_attachment(design_request_id, file_id)
            .await
    }

    /// 設計依頼の成果物をダウンロードする
    pub async fn download_deliverable(
        &self,
        design_request_id: DesignRequestId,
        deliverable_id: DeliverableId,
    ) -> AppResult<AttachmentContent> {
        self.design_request_repository
            .download_deliverable(design_request_id, deliverable_id)
            .await
    }
}
