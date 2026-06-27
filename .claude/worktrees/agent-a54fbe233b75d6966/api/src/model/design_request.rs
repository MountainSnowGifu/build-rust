use chrono::{DateTime, NaiveDate, Utc};
use derive_new::new;
use garde::Validate;
use kernel::model::{
    design_request::{
        Attachment, CancelInfo, Deliverable, Department, Design, DesignRequest,
        DesignRequestStatus, DesignWorkerId, EmployeeId, FileSize, Metadata, PersonName,
        PhoneExtension, ProgressPercent, Requester, WorkStatus,
        command::{CancelDesignRequest, CreateDesignRequest, UpdateAssignee, UpdateWork},
    },
    id::{DeliverableId, DesignRequestId, FileId, UserId},
    value_object::Email,
};
use serde::{Deserialize, Serialize};
use shared::error::{AppError, AppResult};
use std::str::FromStr;

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateDesignRequestRequest {
    #[garde(dive)]
    pub requester: RequesterRequest,
    #[garde(dive)]
    pub design: DesignDetailRequest,
    #[garde(dive)]
    pub attachments: Vec<AttachmentRequest>,
    #[garde(dive)]
    pub metadata: MetadataRequest,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct RequesterRequest {
    #[garde(length(min = 1))]
    pub employee_id: String,
    #[garde(length(min = 1))]
    pub department: String,
    #[garde(length(min = 1))]
    pub name: String,
    #[garde(email)]
    pub email: String,
    #[garde(length(min = 1))]
    pub extension: String,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct DesignDetailRequest {
    #[garde(length(min = 1))]
    pub design_type: String,
    #[garde(length(min = 1))]
    pub project_name: String,
    #[garde(length(min = 1))]
    pub purpose: String,
    #[garde(length(min = 1))]
    pub requirements: String,
    #[garde(skip)]
    pub dimensions: String,
    #[garde(skip)]
    pub budget: String,
    #[garde(skip)]
    pub preferred_deadline: Option<NaiveDate>,
    #[garde(skip)]
    pub notes: String,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentRequest {
    #[garde(length(min = 1))]
    pub file_id: String,
    #[garde(length(min = 1))]
    pub file_name: String,
    #[garde(length(min = 1))]
    pub content_type: String,
    #[garde(range(min = 0))]
    pub size_bytes: i64,
    #[garde(length(min = 1))]
    pub storage_key: String,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct MetadataRequest {
    #[garde(length(min = 1))]
    pub source: String,
    #[garde(skip)]
    pub submitted_at: DateTime<Utc>,
    #[garde(length(min = 1))]
    pub locale: String,
    #[garde(length(min = 1))]
    pub time_zone: String,
}

#[derive(new)]
pub struct CreateDesignRequestRequestWithUserId(UserId, CreateDesignRequestRequest);

impl TryFrom<CreateDesignRequestRequestWithUserId> for CreateDesignRequest {
    type Error = AppError;

    fn try_from(value: CreateDesignRequestRequestWithUserId) -> AppResult<Self> {
        let CreateDesignRequestRequestWithUserId(
            user_id,
            CreateDesignRequestRequest {
                requester,
                design,
                attachments,
                metadata,
            },
        ) = value;
        Ok(Self {
            requester: requester.try_into_requester(user_id)?,
            design: design.into(),
            attachments: attachments
                .into_iter()
                .map(TryInto::try_into)
                .collect::<AppResult<Vec<_>>>()?,
            metadata: metadata.into(),
        })
    }
}

impl RequesterRequest {
    /// `user_id` はクライアントから受け取らず、認証済みユーザーのIDをそのまま用いる
    fn try_into_requester(self, user_id: UserId) -> AppResult<Requester> {
        let RequesterRequest {
            employee_id,
            department,
            name,
            email,
            extension,
        } = self;
        Ok(Requester {
            user_id,
            employee_id: EmployeeId::new(employee_id)?,
            department: Department::new(department)?,
            name: PersonName::new(name)?,
            email: Email::new(email)?,
            extension: PhoneExtension::new(extension)?,
        })
    }
}

impl From<DesignDetailRequest> for Design {
    fn from(value: DesignDetailRequest) -> Self {
        let DesignDetailRequest {
            design_type,
            project_name,
            purpose,
            requirements,
            dimensions,
            budget,
            preferred_deadline,
            notes,
        } = value;
        Self {
            design_type,
            project_name,
            purpose,
            requirements,
            dimensions,
            budget,
            preferred_deadline,
            notes,
        }
    }
}

impl TryFrom<AttachmentRequest> for Attachment {
    type Error = AppError;

    fn try_from(value: AttachmentRequest) -> AppResult<Self> {
        let AttachmentRequest {
            file_id,
            file_name,
            content_type,
            size_bytes,
            storage_key,
        } = value;
        Ok(Self {
            file_id: FileId::from_str(&file_id)
                .map_err(|_| AppError::UnprocessableEntity("invalid file_id format".into()))?,
            file_name,
            content_type,
            size_bytes: FileSize::new(size_bytes)?,
            storage_key,
        })
    }
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAssigneeRequest {
    #[garde(length(min = 1))]
    pub assignee_user_id: String,
}

#[derive(new)]
pub struct UpdateAssigneeRequestWithId(DesignRequestId, UpdateAssigneeRequest);

impl TryFrom<UpdateAssigneeRequestWithId> for UpdateAssignee {
    type Error = AppError;

    fn try_from(value: UpdateAssigneeRequestWithId) -> AppResult<Self> {
        let UpdateAssigneeRequestWithId(
            design_request_id,
            UpdateAssigneeRequest { assignee_user_id },
        ) = value;
        Ok(Self {
            design_request_id,
            assignee_user_id: DesignWorkerId::new(assignee_user_id)?,
        })
    }
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateWorkRequest {
    #[garde(length(min = 1))]
    pub status: String,
    #[garde(range(min = 0, max = 100))]
    pub progress_percent: i64,
    #[garde(skip)]
    pub note: String,
}

#[derive(new)]
pub struct UpdateWorkRequestWithId(DesignRequestId, UpdateWorkRequest);

impl TryFrom<UpdateWorkRequestWithId> for UpdateWork {
    type Error = AppError;

    fn try_from(value: UpdateWorkRequestWithId) -> AppResult<Self> {
        let UpdateWorkRequestWithId(
            design_request_id,
            UpdateWorkRequest {
                status,
                progress_percent,
                note,
            },
        ) = value;
        Ok(Self {
            design_request_id,
            status: DesignRequestStatus::from_str(&status)
                .map_err(|_| AppError::UnprocessableEntity("invalid status".into()))?,
            progress_percent: ProgressPercent::new(progress_percent)?,
            note,
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkStatusResponse {
    pub design_request_id: DesignRequestId,
    pub status: String,
    pub progress_percent: i64,
    pub note: String,
    pub updated_at: DateTime<Utc>,
}

impl From<WorkStatus> for WorkStatusResponse {
    fn from(value: WorkStatus) -> Self {
        let WorkStatus {
            design_request_id,
            status,
            progress_percent,
            note,
            updated_at,
        } = value;
        Self {
            design_request_id,
            status: status.as_ref().to_string(),
            progress_percent: progress_percent.value(),
            note,
            updated_at,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliverableResponse {
    pub deliverable_id: DeliverableId,
    pub file_name: String,
    pub content_type: String,
    pub size_bytes: i64,
    pub uploaded_by: DeliverableUploaderResponse,
    pub uploaded_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliverableUploaderResponse {
    pub user_id: String,
    pub name: String,
}

impl From<Deliverable> for DeliverableResponse {
    fn from(value: Deliverable) -> Self {
        let Deliverable {
            id,
            design_request_id: _,
            file_name,
            content_type,
            size_bytes,
            storage_key: _,
            uploaded_by,
            uploaded_at,
        } = value;
        Self {
            deliverable_id: id,
            file_name,
            content_type,
            size_bytes: size_bytes.value(),
            uploaded_by: DeliverableUploaderResponse {
                user_id: uploaded_by.user_id.into_inner(),
                name: uploaded_by.name.into_inner(),
            },
            uploaded_at,
        }
    }
}

impl From<MetadataRequest> for Metadata {
    fn from(value: MetadataRequest) -> Self {
        let MetadataRequest {
            source,
            submitted_at,
            locale,
            time_zone,
        } = value;
        Self {
            source,
            submitted_at,
            locale,
            time_zone,
        }
    }
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CancelDesignRequestRequest {
    #[garde(length(min = 1))]
    pub reason: String,
}

#[derive(new)]
pub struct CancelDesignRequestRequestWithId(DesignRequestId, CancelDesignRequestRequest);

impl From<CancelDesignRequestRequestWithId> for CancelDesignRequest {
    fn from(value: CancelDesignRequestRequestWithId) -> Self {
        let CancelDesignRequestRequestWithId(
            design_request_id,
            CancelDesignRequestRequest { reason },
        ) = value;
        Self {
            design_request_id,
            reason,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelDesignRequestResponse {
    pub id: DesignRequestId,
    pub status: String,
    pub cancelled_at: DateTime<Utc>,
}

impl From<CancelInfo> for CancelDesignRequestResponse {
    fn from(value: CancelInfo) -> Self {
        let CancelInfo {
            design_request_id,
            status,
            cancelled_at,
        } = value;
        Self {
            id: design_request_id,
            status: status.as_ref().to_string(),
            cancelled_at,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignRequestsResponse {
    pub items: Vec<DesignRequestResponse>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignRequestResponse {
    pub design_request_id: DesignRequestId,
    pub requester: RequesterResponse,
    pub design: DesignDetailResponse,
    pub attachments: Vec<AttachmentResponse>,
    pub deliverables: Vec<DeliverableResponse>,
    pub metadata: MetadataResponse,
    pub assignee_user_id: Option<String>,
    pub status: String,
    pub cancel_reason: Option<String>,
    pub cancelled_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequesterResponse {
    pub user_id: String,
    pub employee_id: String,
    pub department: String,
    pub name: String,
    pub email: String,
    pub extension: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignDetailResponse {
    pub design_type: String,
    pub project_name: String,
    pub purpose: String,
    pub requirements: String,
    pub dimensions: String,
    pub budget: String,
    pub preferred_deadline: Option<NaiveDate>,
    pub notes: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentResponse {
    pub file_id: String,
    pub file_name: String,
    pub content_type: String,
    pub size_bytes: i64,
    pub storage_key: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataResponse {
    pub source: String,
    pub submitted_at: DateTime<Utc>,
    pub locale: String,
    pub time_zone: String,
}

impl From<DesignRequest> for DesignRequestResponse {
    fn from(value: DesignRequest) -> Self {
        // private フィールドには getter 経由でアクセスする (High 3)
        // フィールドを move する前に getter の値を取得しておく
        let assignee_user_id = value.assignee_user_id().map(|id| id.clone().into_inner());
        let status = value.status().as_ref().to_string();
        let cancel_reason = value.cancel_reason().map(ToString::to_string);
        let cancelled_at = value.cancelled_at();

        Self {
            design_request_id: value.id,
            requester: value.requester.into(),
            design: value.design.into(),
            attachments: value.attachments.into_iter().map(Into::into).collect(),
            deliverables: value.deliverables.into_iter().map(Into::into).collect(),
            metadata: value.metadata.into(),
            assignee_user_id,
            status,
            cancel_reason,
            cancelled_at,
        }
    }
}

impl From<Requester> for RequesterResponse {
    fn from(value: Requester) -> Self {
        let Requester {
            user_id,
            employee_id,
            department,
            name,
            email,
            extension,
        } = value;
        Self {
            user_id: user_id.into(),
            employee_id: employee_id.into_inner(),
            department: department.into_inner(),
            name: name.into_inner(),
            email: email.into_inner(),
            extension: extension.into_inner(),
        }
    }
}

impl From<Design> for DesignDetailResponse {
    fn from(value: Design) -> Self {
        let Design {
            design_type,
            project_name,
            purpose,
            requirements,
            dimensions,
            budget,
            preferred_deadline,
            notes,
        } = value;
        Self {
            design_type,
            project_name,
            purpose,
            requirements,
            dimensions,
            budget,
            preferred_deadline,
            notes,
        }
    }
}

impl From<Attachment> for AttachmentResponse {
    fn from(value: Attachment) -> Self {
        let Attachment {
            file_id,
            file_name,
            content_type,
            size_bytes,
            storage_key,
        } = value;
        Self {
            file_id: file_id.to_string(),
            file_name,
            content_type,
            size_bytes: size_bytes.value(),
            storage_key,
        }
    }
}

impl From<Metadata> for MetadataResponse {
    fn from(value: Metadata) -> Self {
        let Metadata {
            source,
            submitted_at,
            locale,
            time_zone,
        } = value;
        Self {
            source,
            submitted_at,
            locale,
            time_zone,
        }
    }
}
