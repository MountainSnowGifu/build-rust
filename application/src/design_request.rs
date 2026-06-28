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
use kernel::repository::file::FileRepository;
use shared::error::{AppError, AppResult};

#[derive(new)]
pub struct DesignRequestUseCase {
    design_request_repository: Arc<dyn DesignRequestRepository>,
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

    /// 設計依頼の担当者を割り当てる
    pub async fn assign(&self, event: UpdateAssignee) -> AppResult<()> {
        let design_request = self
            .design_request_repository
            .find_by_id(event.design_request_id)
            .await?
            .ok_or(AppError::EntityNotFound(
                "specified design request not found".into(),
            ))?;

        let previous_assignee = design_request.assignee_user_id().cloned();

        // previous_assignee_user_id を含めてリポジトリへ渡し、
        // カウント更新も含めた3操作を単一トランザクションで完結させる
        self.design_request_repository
            .update_assignee(UpdateAssignee {
                previous_assignee_user_id: previous_assignee,
                ..event
            })
            .await?;

        Ok(())
    }

    /// 設計依頼の進捗・作業内容を更新する。Completed への遷移時のカウント減算はリポジトリが担う。
    pub async fn update_work(&self, event: UpdateWork) -> AppResult<WorkStatus> {
        self.design_request_repository.update_work(event).await
    }

    /// 設計依頼に成果物をアップロードする。DB 保存失敗時はファイルを補償削除する。
    pub async fn upload_deliverable(&self, event: UploadDeliverable) -> AppResult<Deliverable> {
        let UploadDeliverable {
            design_request_id,
            file_name,
            content_type,
            data,
        } = event;

        // ドメインロジック: 担当者を確認
        let design_request = self
            .design_request_repository
            .find_by_id(design_request_id)
            .await?
            .ok_or(AppError::EntityNotFound(
                "specified design request not found".into(),
            ))?;
        let assignee_user_id = design_request.ensure_assignee_for_upload()?;

        // ファイル保存
        let deliverable_id = kernel::model::id::DeliverableId::new();
        let size_bytes = data.len() as i64;
        let safe_name = std::path::Path::new(&file_name)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file");
        let storage_key = format!("data/deliverables/{deliverable_id}_{safe_name}");

        self.file_repository.save(storage_key.clone(), data).await?;

        // DB 保存 — 失敗したらファイルを補償削除してエラーを返す
        match self
            .design_request_repository
            .save_deliverable(SaveDeliverable {
                deliverable_id,
                design_request_id,
                file_name,
                content_type,
                size_bytes,
                storage_key: storage_key.clone(),
                assignee_user_id,
            })
            .await
        {
            Ok(d) => Ok(d),
            Err(e) => {
                let _ = self.file_repository.delete(storage_key).await;
                Err(e)
            }
        }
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

    /// 設計依頼をキャンセルする。集約のドメインメソッドで状態遷移を検証し、
    /// リポジトリへカウント減算も含めて一括委譲する。
    pub async fn cancel(&self, event: CancelDesignRequest) -> AppResult<CancelInfo> {
        let CancelDesignRequest {
            design_request_id,
            reason,
        } = event;

        let mut design_request = self
            .design_request_repository
            .find_by_id(design_request_id)
            .await?
            .ok_or(AppError::EntityNotFound(
                "specified design request not found".into(),
            ))?;

        // Completed 済みはカウントが既にデクリメント済みのため減算対象外
        let assignee_to_decrement = if design_request.status() != DesignRequestStatus::Completed {
            design_request.assignee_user_id().cloned()
        } else {
            None
        };

        let cancel_info = design_request.cancel(reason)?;

        self.design_request_repository
            .save_cancel(cancel_info.clone(), assignee_to_decrement)
            .await?;

        Ok(cancel_info)
    }

    /// 設計依頼を削除する。削除可能性はドメインメソッドで検証し、
    /// カウント減算はリポジトリの delete トランザクション内で行う。
    pub async fn delete(&self, design_request_id: DesignRequestId) -> AppResult<()> {
        let design_request = self
            .design_request_repository
            .find_by_id(design_request_id)
            .await?
            .ok_or(AppError::EntityNotFound(
                "specified design request not found".into(),
            ))?;

        design_request.ensure_deletable()?;

        let assignee_to_decrement = design_request.assignee_user_id().cloned();

        self.design_request_repository
            .delete(design_request_id, assignee_to_decrement)
            .await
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
