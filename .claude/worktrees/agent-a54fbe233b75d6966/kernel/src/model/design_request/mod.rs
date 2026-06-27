use chrono::{DateTime, NaiveDate, Utc};
use strum::{AsRefStr, EnumString};

use crate::model::id::{DeliverableId, DesignRequestId, FileId, UserId};
use crate::model::value_object::Email;
use shared::error::{AppError, AppResult};

pub mod command;
pub mod value_object;

pub use value_object::{Department, EmployeeId, FileSize, PersonName, PhoneExtension};
// DesignWorkerId は design_worker モジュールに定義されているが、
// 後方互換性のためここでも再エクスポートする (Medium 6)
pub use crate::model::design_worker::DesignWorkerId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, AsRefStr, EnumString, Default)]
pub enum DesignRequestStatus {
    #[default]
    #[strum(serialize = "NOT_STARTED")]
    NotStarted,
    #[strum(serialize = "RECEIVED")]
    Received,
    #[strum(serialize = "IN_PROGRESS")]
    InProgress,
    #[strum(serialize = "WAITING_REVIEW")]
    WaitingReview,
    #[strum(serialize = "COMPLETED")]
    Completed,
    #[strum(serialize = "CANCELLED")]
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ProgressPercent(i64);

impl ProgressPercent {
    pub fn new(value: i64) -> AppResult<Self> {
        if !(0..=100).contains(&value) {
            return Err(AppError::UnprocessableEntity(
                "progress_percent must be between 0 and 100".into(),
            ));
        }
        Ok(Self(value))
    }

    pub fn value(self) -> i64 {
        self.0
    }
}

/// 設計依頼集約のルートエンティティ
#[derive(Debug)]
pub struct DesignRequest {
    pub id: DesignRequestId,
    pub requester: Requester,
    pub design: Design,
    pub attachments: Vec<Attachment>,
    pub deliverables: Vec<Deliverable>,
    pub metadata: Metadata,
    // ドメインが管理する状態フィールドは private にして getter 経由でアクセスする
    assignee_user_id: Option<DesignWorkerId>,
    status: DesignRequestStatus,
    cancel_reason: Option<String>,
    cancelled_at: Option<DateTime<Utc>>,
}

impl DesignRequest {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: DesignRequestId,
        requester: Requester,
        design: Design,
        attachments: Vec<Attachment>,
        deliverables: Vec<Deliverable>,
        metadata: Metadata,
        assignee_user_id: Option<DesignWorkerId>,
        status: DesignRequestStatus,
        cancel_reason: Option<String>,
        cancelled_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id,
            requester,
            design,
            attachments,
            deliverables,
            metadata,
            assignee_user_id,
            status,
            cancel_reason,
            cancelled_at,
        }
    }

    // ---- getters ----

    pub fn status(&self) -> DesignRequestStatus {
        self.status
    }

    pub fn cancel_reason(&self) -> Option<&str> {
        self.cancel_reason.as_deref()
    }

    pub fn cancelled_at(&self) -> Option<DateTime<Utc>> {
        self.cancelled_at
    }

    pub fn assignee_user_id(&self) -> Option<&DesignWorkerId> {
        self.assignee_user_id.as_ref()
    }

    // ---- ドメインメソッド ----

    /// 設計依頼をキャンセルする。すでにキャンセル済みの場合はエラーを返す。
    pub fn cancel(&self) -> AppResult<CancelInfo> {
        if self.status == DesignRequestStatus::Cancelled {
            return Err(AppError::UnprocessableEntity(
                "design request has already been cancelled".into(),
            ));
        }
        Ok(CancelInfo {
            design_request_id: self.id,
            status: DesignRequestStatus::Cancelled,
            cancelled_at: Utc::now(),
        })
    }

    /// 削除可能かどうかを検証する。作業が開始済みの場合は削除できない。
    pub fn ensure_deletable(&self) -> AppResult<()> {
        if self.status != DesignRequestStatus::NotStarted {
            return Err(AppError::UnprocessableEntity(
                "design request cannot be deleted because it has already started".into(),
            ));
        }
        Ok(())
    }

    /// 成果物をアップロードできる担当者を返す。担当者が未割当の場合はエラーを返す。
    pub fn ensure_assignee_for_upload(&self) -> AppResult<DesignWorkerId> {
        self.assignee_user_id
            .clone()
            .ok_or(AppError::UnprocessableEntity(
                "design request has no assignee, cannot accept deliverable".into(),
            ))
    }
}

#[derive(Debug, Clone)]
pub struct Requester {
    pub user_id: UserId,
    pub employee_id: EmployeeId,
    pub department: Department,
    pub name: PersonName,
    pub email: Email,
    pub extension: PhoneExtension,
}

#[derive(Debug, Clone)]
pub struct Design {
    pub design_type: String,
    pub project_name: String,
    pub purpose: String,
    pub requirements: String,
    pub dimensions: String,
    pub budget: String,
    pub preferred_deadline: Option<NaiveDate>,
    pub notes: String,
}

/// 添付ファイル。file_id は FileId 型 (アップロード済みファイルへの参照)
#[derive(Debug, Clone)]
pub struct Attachment {
    pub file_id: FileId,
    pub file_name: String,
    pub content_type: String,
    pub size_bytes: FileSize,
    pub storage_key: String,
}

#[derive(Debug)]
pub struct AttachmentContent {
    pub file_name: String,
    pub content_type: String,
    pub storage_key: String,
}

#[derive(Debug, Clone)]
pub struct Metadata {
    pub source: String,
    pub submitted_at: DateTime<Utc>,
    pub locale: String,
    pub time_zone: String,
}

#[derive(Debug)]
pub struct WorkStatus {
    pub design_request_id: DesignRequestId,
    pub status: DesignRequestStatus,
    pub progress_percent: ProgressPercent,
    pub note: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug)]
pub struct CancelInfo {
    pub design_request_id: DesignRequestId,
    pub status: DesignRequestStatus,
    pub cancelled_at: DateTime<Utc>,
}

#[derive(Debug)]
pub struct Deliverable {
    pub id: DeliverableId,
    pub design_request_id: DesignRequestId,
    pub file_name: String,
    pub content_type: String,
    pub size_bytes: FileSize,
    pub storage_key: String,
    pub uploaded_by: DeliverableUploader,
    pub uploaded_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct DeliverableUploader {
    pub user_id: DesignWorkerId,
    pub name: PersonName,
}
