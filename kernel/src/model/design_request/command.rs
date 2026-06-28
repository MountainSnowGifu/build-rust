use super::{
    Attachment, Design, DesignRequestStatus, DesignWorkerId, Metadata, ProgressPercent, Requester,
};
use crate::model::id::{DeliverableId, DesignRequestId};

pub struct CreateDesignRequest {
    pub requester: Requester,
    pub design: Design,
    pub attachments: Vec<Attachment>,
    pub metadata: Metadata,
}

pub struct UpdateAssignee {
    pub design_request_id: DesignRequestId,
    pub assignee_user_id: DesignWorkerId,
    /// 現在の担当者。リポジトリ内でカウント更新をアトミックに行うために渡す。
    pub previous_assignee_user_id: Option<DesignWorkerId>,
}

pub struct UpdateWork {
    pub design_request_id: DesignRequestId,
    pub status: DesignRequestStatus,
    pub progress_percent: ProgressPercent,
    pub note: String,
}

pub struct UploadDeliverable {
    pub design_request_id: DesignRequestId,
    pub file_name: String,
    pub content_type: String,
    pub data: Vec<u8>,
}

/// DB への成果物保存コマンド。ファイルI/Oはアプリケーション層で完了した後に使用する。
pub struct SaveDeliverable {
    pub deliverable_id: DeliverableId,
    pub design_request_id: DesignRequestId,
    pub file_name: String,
    pub content_type: String,
    pub size_bytes: i64,
    pub storage_key: String,
    pub assignee_user_id: DesignWorkerId,
}

pub struct DeleteDeliverable {
    pub design_request_id: DesignRequestId,
    pub deliverable_id: DeliverableId,
}

pub struct CancelDesignRequest {
    pub design_request_id: DesignRequestId,
    pub reason: String,
}
