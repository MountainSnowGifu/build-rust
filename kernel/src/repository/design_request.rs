use async_trait::async_trait;
use shared::error::AppResult;

use crate::model::{
    design_request::{
        AttachmentContent, CancelInfo, Deliverable, DesignRequest, WorkStatus,
        command::{
            CreateDesignRequest, DeleteDeliverable, SaveDeliverable, UpdateAssignee, UpdateWork,
        },
    },
    design_worker::DesignWorkerId,
    id::{DeliverableId, DesignRequestId, FileId, UserId},
};

#[mockall::automock]
#[async_trait]
pub trait DesignRequestRepository: Send + Sync {
    /// 設計依頼を作成し、作成されたエンティティを返す (Medium 8: create-then-read を廃止)
    async fn create(&self, event: CreateDesignRequest) -> AppResult<DesignRequest>;
    async fn find_all(&self) -> AppResult<Vec<DesignRequest>>;
    async fn find_by_requester_user_id(
        &self,
        requester_user_id: &UserId,
    ) -> AppResult<Vec<DesignRequest>>;
    async fn find_by_id(
        &self,
        design_request_id: DesignRequestId,
    ) -> AppResult<Option<DesignRequest>>;
    /// 担当者を更新する。設計担当者カウントの更新はアプリケーション層の責務。
    async fn update_assignee(&self, event: UpdateAssignee) -> AppResult<()>;
    /// 作業状態を更新する。設計担当者カウントの更新はアプリケーション層の責務。
    async fn update_work(&self, event: UpdateWork) -> AppResult<WorkStatus>;
    /// 成果物を DB に保存する。ファイルI/Oはアプリケーション層で実施済みであること。
    async fn save_deliverable(&self, event: SaveDeliverable) -> AppResult<Deliverable>;
    /// 成果物を DB から削除し、ファイルの storage_key を返す。ファイル削除はアプリケーション層の責務。
    async fn delete_deliverable(&self, event: DeleteDeliverable) -> AppResult<Option<String>>;
    /// キャンセル情報を保存し、assignee_to_decrement が Some なら担当者カウントを同一 TX で減算する。
    async fn save_cancel(
        &self,
        cancel_info: CancelInfo,
        assignee_to_decrement: Option<DesignWorkerId>,
    ) -> AppResult<()>;
    /// 設計依頼を削除し、assignee_to_decrement が Some なら担当者カウントを同一 TX で減算する。
    async fn delete(
        &self,
        design_request_id: DesignRequestId,
        assignee_to_decrement: Option<DesignWorkerId>,
    ) -> AppResult<()>;
    async fn download_attachment(
        &self,
        design_request_id: DesignRequestId,
        file_id: FileId,
    ) -> AppResult<AttachmentContent>;
    async fn download_deliverable(
        &self,
        design_request_id: DesignRequestId,
        deliverable_id: DeliverableId,
    ) -> AppResult<AttachmentContent>;
}

