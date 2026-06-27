use crate::database::sqlite_uuid::SqliteUuid;
use chrono::{DateTime, NaiveDate, Utc};
use kernel::model::{
    design_request::{
        Attachment, Deliverable, DeliverableUploader, Department, Design, DesignRequest,
        DesignRequestStatus, DesignWorkerId, EmployeeId, FileSize, Metadata, PersonName,
        PhoneExtension, Requester,
    },
    id::{DeliverableId, DesignRequestId, FileId, UserId},
    value_object::Email,
};
use shared::error::{AppError, AppResult};
use std::str::FromStr;

pub(crate) struct DesignRequestRow {
    pub(crate) design_request_id: SqliteUuid,
    pub requester_user_id: String,
    pub requester_employee_id: String,
    pub requester_department: String,
    pub requester_name: String,
    pub requester_email: String,
    pub requester_extension: String,
    pub design_type: String,
    pub project_name: String,
    pub purpose: String,
    pub requirements: String,
    pub dimensions: String,
    pub budget: String,
    pub preferred_deadline: Option<NaiveDate>,
    pub notes: String,
    pub source: String,
    pub submitted_at: DateTime<Utc>,
    pub locale: String,
    pub time_zone: String,
    pub assignee_user_id: Option<String>,
    pub status: String,
    pub cancel_reason: Option<String>,
    pub cancelled_at: Option<DateTime<Utc>>,
}

impl DesignRequestRow {
    pub fn into_design_request(
        self,
        attachments: Vec<Attachment>,
        deliverables: Vec<Deliverable>,
    ) -> AppResult<DesignRequest> {
        let DesignRequestRow {
            design_request_id,
            requester_user_id,
            requester_employee_id,
            requester_department,
            requester_name,
            requester_email,
            requester_extension,
            design_type,
            project_name,
            purpose,
            requirements,
            dimensions,
            budget,
            preferred_deadline,
            notes,
            source,
            submitted_at,
            locale,
            time_zone,
            assignee_user_id,
            status,
            cancel_reason,
            cancelled_at,
        } = self;
        let status = DesignRequestStatus::from_str(&status)
            .map_err(|e| AppError::ConversionEntityError(e.to_string()))?;
        let assignee_user_id = assignee_user_id.map(DesignWorkerId::new).transpose()?;
        Ok(DesignRequest::new(
            DesignRequestId::from(design_request_id.0),
            Requester {
                user_id: UserId::from_str(&requester_user_id)?,
                employee_id: EmployeeId::new(requester_employee_id)?,
                department: Department::new(requester_department)?,
                name: PersonName::new(requester_name)?,
                email: Email::new(requester_email)?,
                extension: PhoneExtension::new(requester_extension)?,
            },
            Design {
                design_type,
                project_name,
                purpose,
                requirements,
                dimensions,
                budget,
                preferred_deadline,
                notes,
            },
            attachments,
            deliverables,
            Metadata {
                source,
                submitted_at,
                locale,
                time_zone,
            },
            assignee_user_id,
            status,
            cancel_reason,
            cancelled_at,
        ))
    }
}

#[derive(sqlx::FromRow)]
pub struct DesignRequestAttachmentRow {
    pub design_request_id: String,
    pub file_id: String,
    pub file_name: String,
    pub content_type: String,
    pub size_bytes: i64,
    pub storage_key: String,
}

pub(crate) struct DesignRequestDeliverableRow {
    pub(crate) deliverable_id: SqliteUuid,
    pub(crate) design_request_id: SqliteUuid,
    pub file_name: String,
    pub content_type: String,
    pub size_bytes: i64,
    pub storage_key: String,
    pub uploaded_by_user_id: String,
    pub uploaded_by_name: String,
    pub uploaded_at: DateTime<Utc>,
}

impl TryFrom<DesignRequestDeliverableRow> for Deliverable {
    type Error = AppError;

    fn try_from(value: DesignRequestDeliverableRow) -> AppResult<Self> {
        let DesignRequestDeliverableRow {
            deliverable_id,
            design_request_id,
            file_name,
            content_type,
            size_bytes,
            storage_key,
            uploaded_by_user_id,
            uploaded_by_name,
            uploaded_at,
        } = value;
        Ok(Self {
            id: DeliverableId::from(deliverable_id.0),
            design_request_id: DesignRequestId::from(design_request_id.0),
            file_name,
            content_type,
            size_bytes: FileSize::new(size_bytes)?,
            storage_key,
            uploaded_by: DeliverableUploader {
                user_id: DesignWorkerId::new(uploaded_by_user_id)?,
                name: PersonName::new(uploaded_by_name)?,
            },
            uploaded_at,
        })
    }
}

impl TryFrom<DesignRequestAttachmentRow> for Attachment {
    type Error = AppError;

    fn try_from(value: DesignRequestAttachmentRow) -> AppResult<Self> {
        let DesignRequestAttachmentRow {
            design_request_id: _,
            file_id,
            file_name,
            content_type,
            size_bytes,
            storage_key,
        } = value;
        Ok(Self {
            file_id: FileId::from_str(&file_id)
                .map_err(|e| AppError::ConversionEntityError(e.to_string()))?,
            file_name,
            content_type,
            size_bytes: FileSize::new(size_bytes)?,
            storage_key,
        })
    }
}
