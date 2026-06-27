use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use derive_new::new;

use crate::database::ConnectionPool;
use crate::database::model::design_request::{
    DesignRequestAttachmentRow, DesignRequestDeliverableRow, DesignRequestRow,
};
use crate::database::sqlite_uuid::SqliteUuid;
use kernel::model::{
    design_request::{
        Attachment, AttachmentContent, Deliverable, DesignRequest, DesignRequestStatus,
        FileSize, PersonName, WorkStatus,
        command::{
            CreateDesignRequest, DeleteDeliverable, SaveDeliverable, UpdateAssignee, UpdateWork,
        },
    },
    id::{DeliverableId, DesignRequestId, FileId, UserId},
};
use kernel::repository::design_request::DesignRequestRepository;
use shared::error::{AppError, AppResult};

#[derive(new)]
pub struct DesignRequestRepositoryImpl {
    db: ConnectionPool,
}

#[async_trait]
impl DesignRequestRepository for DesignRequestRepositoryImpl {
    /// 設計依頼を作成し、作成されたエンティティを返す (Medium 8)
    async fn create(&self, event: CreateDesignRequest) -> AppResult<DesignRequest> {
        let CreateDesignRequest {
            requester,
            design,
            attachments,
            metadata,
        } = event;

        let design_request_id = DesignRequestId::new();
        let design_request_id_value = SqliteUuid(design_request_id.raw());

        let mut tx = self.db.begin().await?;

        let requester_user_id = requester.user_id.to_string();
        let requester_employee_id = requester.employee_id.as_str();
        let requester_department = requester.department.as_str();
        let requester_name = requester.name.as_str();
        let requester_email = requester.email.as_str();
        let requester_extension = requester.extension.as_str();

        sqlx::query!(
            r#"
                INSERT INTO design_requests (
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
                    time_zone
                )
                VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            design_request_id_value,
            requester_user_id,
            requester_employee_id,
            requester_department,
            requester_name,
            requester_email,
            requester_extension,
            design.design_type,
            design.project_name,
            design.purpose,
            design.requirements,
            design.dimensions,
            design.budget,
            design.preferred_deadline,
            design.notes,
            metadata.source,
            metadata.submitted_at,
            metadata.locale,
            metadata.time_zone,
        )
        .execute(&mut *tx)
        .await
        .map_err(AppError::SpecificOperationError)?;

        for attachment in &attachments {
            let file_id_str = attachment.file_id.to_string();
            let size_bytes = attachment.size_bytes.value();
            let design_request_id_value = SqliteUuid(design_request_id.raw());
            sqlx::query!(
                r#"
                    INSERT INTO design_request_attachments (
                        design_request_id,
                        file_id,
                        file_name,
                        content_type,
                        size_bytes,
                        storage_key
                    )
                    VALUES (?, ?, ?, ?, ?, ?)
                "#,
                design_request_id_value,
                file_id_str,
                attachment.file_name,
                attachment.content_type,
                size_bytes,
                attachment.storage_key,
            )
            .execute(&mut *tx)
            .await
            .map_err(AppError::SpecificOperationError)?;
        }

        tx.commit().await.map_err(AppError::TransactionError)?;

        // DB への往復を避けるため、挿入したデータからエンティティを組み立てて返す
        Ok(DesignRequest::new(
            design_request_id,
            requester,
            design,
            attachments,
            vec![],
            metadata,
            None,
            DesignRequestStatus::NotStarted,
            None,
            None,
        ))
    }

    async fn find_all(&self) -> AppResult<Vec<DesignRequest>> {
        let rows: Vec<DesignRequestRow> = sqlx::query_as!(
            DesignRequestRow,
            r#"
                SELECT
                    design_request_id AS "design_request_id: SqliteUuid",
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
                    preferred_deadline AS "preferred_deadline: chrono::NaiveDate",
                    notes,
                    source,
                    submitted_at AS "submitted_at: chrono::DateTime<chrono::Utc>",
                    locale,
                    time_zone,
                    assignee_user_id,
                    status,
                    cancel_reason,
                    cancelled_at AS "cancelled_at: chrono::DateTime<chrono::Utc>"
                FROM design_requests
                ORDER BY created_at DESC
            "#,
        )
        .fetch_all(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        if rows.is_empty() {
            return Ok(vec![]);
        }

        let mut attachments_map = self.fetch_attachments_for_all().await?;
        let mut deliverables_map = self.fetch_deliverables_for_all().await?;

        let mut design_requests = Vec::with_capacity(rows.len());
        for row in rows {
            let id_key = row.design_request_id.0.to_string();
            let attachments = attachments_map.remove(&id_key).unwrap_or_default();
            let deliverables = deliverables_map.remove(&id_key).unwrap_or_default();
            design_requests.push(row.into_design_request(attachments, deliverables)?);
        }

        Ok(design_requests)
    }

    async fn find_by_requester_user_id(
        &self,
        requester_user_id: &UserId,
    ) -> AppResult<Vec<DesignRequest>> {
        let requester_user_id_str = requester_user_id.to_string();

        let rows: Vec<DesignRequestRow> = sqlx::query_as!(
            DesignRequestRow,
            r#"
                SELECT
                    design_request_id AS "design_request_id: SqliteUuid",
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
                    preferred_deadline AS "preferred_deadline: chrono::NaiveDate",
                    notes,
                    source,
                    submitted_at AS "submitted_at: chrono::DateTime<chrono::Utc>",
                    locale,
                    time_zone,
                    assignee_user_id,
                    status,
                    cancel_reason,
                    cancelled_at AS "cancelled_at: chrono::DateTime<chrono::Utc>"
                FROM design_requests
                WHERE requester_user_id = ?
                ORDER BY created_at DESC
            "#,
            requester_user_id_str
        )
        .fetch_all(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        if rows.is_empty() {
            return Ok(vec![]);
        }

        let mut attachments_map = self
            .fetch_attachments_by_requester(&requester_user_id_str)
            .await?;
        let mut deliverables_map = self
            .fetch_deliverables_by_requester(&requester_user_id_str)
            .await?;

        let mut design_requests = Vec::with_capacity(rows.len());
        for row in rows {
            let id_key = row.design_request_id.0.to_string();
            let attachments = attachments_map.remove(&id_key).unwrap_or_default();
            let deliverables = deliverables_map.remove(&id_key).unwrap_or_default();
            design_requests.push(row.into_design_request(attachments, deliverables)?);
        }

        Ok(design_requests)
    }

    async fn find_by_id(
        &self,
        design_request_id: DesignRequestId,
    ) -> AppResult<Option<DesignRequest>> {
        let design_request_id_value = SqliteUuid(design_request_id.raw());
        let row: Option<DesignRequestRow> = sqlx::query_as!(
            DesignRequestRow,
            r#"
                SELECT
                    design_request_id AS "design_request_id: SqliteUuid",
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
                    preferred_deadline AS "preferred_deadline: chrono::NaiveDate",
                    notes,
                    source,
                    submitted_at AS "submitted_at: chrono::DateTime<chrono::Utc>",
                    locale,
                    time_zone,
                    assignee_user_id,
                    status,
                    cancel_reason,
                    cancelled_at AS "cancelled_at: chrono::DateTime<chrono::Utc>"
                FROM design_requests
                WHERE design_request_id = ?
            "#,
            design_request_id_value
        )
        .fetch_optional(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        let row = match row {
            Some(row) => row,
            None => return Ok(None),
        };

        let attachments = self.find_attachments(design_request_id).await?;
        let deliverables = self.find_deliverables(design_request_id).await?;

        Ok(Some(row.into_design_request(attachments, deliverables)?))
    }

    /// 担当者を更新する。設計担当者カウントの更新はアプリケーション層が担う (Critical 1)
    async fn update_assignee(&self, event: UpdateAssignee) -> AppResult<()> {
        let UpdateAssignee {
            design_request_id,
            assignee_user_id,
        } = event;

        let assignee_user_id_str = assignee_user_id.as_str();

        let worker_exists: bool = sqlx::query_scalar!(
            r#"SELECT EXISTS(SELECT 1 FROM design_workers WHERE user_id = ?) AS "exists: bool""#,
            assignee_user_id_str
        )
        .fetch_one(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?
        .unwrap_or(false);

        if !worker_exists {
            return Err(AppError::EntityNotFound(
                "specified design worker not found".into(),
            ));
        }

        let design_request_id_value = SqliteUuid(design_request_id.raw());
        sqlx::query!(
            r#"
                UPDATE design_requests
                SET assignee_user_id = ?
                WHERE design_request_id = ?
            "#,
            assignee_user_id_str,
            design_request_id_value
        )
        .execute(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        Ok(())
    }

    /// 作業状態を更新する。設計担当者カウントの更新はアプリケーション層が担う (Critical 1)
    async fn update_work(&self, event: UpdateWork) -> AppResult<WorkStatus> {
        let UpdateWork {
            design_request_id,
            status,
            progress_percent,
            note,
        } = event;

        let status_str = status.as_ref();
        let progress_percent_value = progress_percent.value();
        let design_request_id_value = SqliteUuid(design_request_id.raw());

        let updated_at = sqlx::query_scalar!(
            r#"
                UPDATE design_requests
                SET status = ?, progress_percent = ?, work_note = ?
                WHERE design_request_id = ?
                RETURNING updated_at AS "updated_at: chrono::DateTime<chrono::Utc>"
            "#,
            status_str,
            progress_percent_value,
            note,
            design_request_id_value
        )
        .fetch_optional(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?
        .ok_or(AppError::EntityNotFound(
            "specified design request not found".into(),
        ))?;

        Ok(WorkStatus {
            design_request_id,
            status,
            progress_percent,
            note,
            updated_at,
        })
    }

    /// 成果物を DB に保存する。ファイルI/Oはアプリケーション層で実施済み (High 5, Critical 2)
    async fn save_deliverable(&self, event: SaveDeliverable) -> AppResult<Deliverable> {
        let SaveDeliverable {
            deliverable_id,
            design_request_id,
            file_name,
            content_type,
            size_bytes,
            storage_key,
            assignee_user_id,
        } = event;

        let deliverable_id_value = SqliteUuid(deliverable_id.raw());
        let design_request_id_value = SqliteUuid(design_request_id.raw());
        let assignee_user_id_str = assignee_user_id.as_str();

        let uploaded_at = sqlx::query_scalar!(
            r#"
                INSERT INTO design_request_deliverables (
                    deliverable_id,
                    design_request_id,
                    file_name,
                    content_type,
                    size_bytes,
                    storage_key,
                    uploaded_by_user_id
                )
                VALUES (?, ?, ?, ?, ?, ?, ?)
                RETURNING uploaded_at AS "uploaded_at: chrono::DateTime<chrono::Utc>"
            "#,
            deliverable_id_value,
            design_request_id_value,
            file_name,
            content_type,
            size_bytes,
            storage_key,
            assignee_user_id_str,
        )
        .fetch_one(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        let uploaded_by_name = sqlx::query_scalar!(
            r#"SELECT name FROM design_workers WHERE user_id = ?"#,
            assignee_user_id_str
        )
        .fetch_one(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        Ok(Deliverable {
            id: deliverable_id,
            design_request_id,
            file_name,
            content_type,
            size_bytes: FileSize::new(size_bytes)?,
            storage_key,
            uploaded_by: kernel::model::design_request::DeliverableUploader {
                user_id: assignee_user_id,
                name: PersonName::new(uploaded_by_name)?,
            },
            uploaded_at,
        })
    }

    /// 成果物を DB から削除し、ファイルの storage_key を返す。ファイル削除はアプリケーション層の責務 (High 5)
    async fn delete_deliverable(&self, event: DeleteDeliverable) -> AppResult<Option<String>> {
        let DeleteDeliverable {
            design_request_id,
            deliverable_id,
        } = event;

        let deliverable_id_value = SqliteUuid(deliverable_id.raw());
        let design_request_id_value = SqliteUuid(design_request_id.raw());

        let storage_key = sqlx::query_scalar!(
            r#"
                SELECT storage_key
                FROM design_request_deliverables
                WHERE deliverable_id = ? AND design_request_id = ?
            "#,
            deliverable_id_value,
            design_request_id_value
        )
        .fetch_optional(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?
        .ok_or(AppError::EntityNotFound(
            "specified deliverable not found".into(),
        ))?;

        let deliverable_id_value = SqliteUuid(deliverable_id.raw());
        sqlx::query!(
            r#"DELETE FROM design_request_deliverables WHERE deliverable_id = ?"#,
            deliverable_id_value
        )
        .execute(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        Ok(Some(storage_key))
    }

    /// キャンセル情報を DB に保存する。ドメインロジック (cancel()) はアプリケーション層の責務 (Critical 2)
    async fn save_cancel(
        &self,
        design_request_id: DesignRequestId,
        reason: String,
        status: DesignRequestStatus,
        cancelled_at: DateTime<Utc>,
    ) -> AppResult<()> {
        let design_request_id_value = SqliteUuid(design_request_id.raw());
        let status_str = status.as_ref();

        sqlx::query!(
            r#"
                UPDATE design_requests
                SET status = ?, cancel_reason = ?, cancelled_at = ?
                WHERE design_request_id = ?
            "#,
            status_str,
            reason,
            cancelled_at,
            design_request_id_value
        )
        .execute(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        Ok(())
    }

    /// 設計依頼を DB から削除する。削除可能性検証はアプリケーション層の責務 (Critical 2)
    async fn delete(&self, design_request_id: DesignRequestId) -> AppResult<()> {
        let design_request_id_value = SqliteUuid(design_request_id.raw());
        sqlx::query!(
            r#"DELETE FROM design_requests WHERE design_request_id = ?"#,
            design_request_id_value
        )
        .execute(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        Ok(())
    }

    async fn download_attachment(
        &self,
        design_request_id: DesignRequestId,
        file_id: FileId,
    ) -> AppResult<AttachmentContent> {
        let design_request_id_value = SqliteUuid(design_request_id.raw());
        let file_id_str = file_id.to_string();
        let row = sqlx::query!(
            r#"
                SELECT file_name, content_type, storage_key
                FROM design_request_attachments
                WHERE design_request_id = ? AND file_id = ?
            "#,
            design_request_id_value,
            file_id_str
        )
        .fetch_optional(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?
        .ok_or(AppError::EntityNotFound(
            "specified attachment not found".into(),
        ))?;

        Ok(AttachmentContent {
            file_name: row.file_name,
            content_type: row.content_type,
            storage_key: row.storage_key,
        })
    }

    async fn download_deliverable(
        &self,
        design_request_id: DesignRequestId,
        deliverable_id: DeliverableId,
    ) -> AppResult<AttachmentContent> {
        let design_request_id_value = SqliteUuid(design_request_id.raw());
        let deliverable_id_value = SqliteUuid(deliverable_id.raw());
        let row = sqlx::query!(
            r#"
                SELECT file_name, content_type, storage_key
                FROM design_request_deliverables
                WHERE design_request_id = ? AND deliverable_id = ?
            "#,
            design_request_id_value,
            deliverable_id_value
        )
        .fetch_optional(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?
        .ok_or(AppError::EntityNotFound(
            "specified deliverable not found".into(),
        ))?;

        Ok(AttachmentContent {
            file_name: row.file_name,
            content_type: row.content_type,
            storage_key: row.storage_key,
        })
    }
}

impl DesignRequestRepositoryImpl {
    async fn find_attachments(
        &self,
        design_request_id: DesignRequestId,
    ) -> AppResult<Vec<Attachment>> {
        let design_request_id_value = SqliteUuid(design_request_id.raw());
        let attachments: Vec<DesignRequestAttachmentRow> = sqlx::query_as!(
            DesignRequestAttachmentRow,
            r#"
                SELECT
                    design_request_id,
                    file_id,
                    file_name,
                    content_type,
                    size_bytes,
                    storage_key
                FROM design_request_attachments
                WHERE design_request_id = ?
            "#,
            design_request_id_value
        )
        .fetch_all(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        attachments.into_iter().map(TryInto::try_into).collect()
    }

    async fn fetch_attachments_for_all(
        &self,
    ) -> AppResult<HashMap<String, Vec<Attachment>>> {
        let rows: Vec<DesignRequestAttachmentRow> = sqlx::query_as!(
            DesignRequestAttachmentRow,
            r#"
                SELECT design_request_id, file_id, file_name, content_type, size_bytes, storage_key
                FROM design_request_attachments
            "#,
        )
        .fetch_all(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        let mut map: HashMap<String, Vec<Attachment>> = HashMap::new();
        for row in rows {
            let id = row.design_request_id.clone();
            map.entry(id).or_default().push(row.try_into()?);
        }
        Ok(map)
    }

    async fn fetch_attachments_by_requester(
        &self,
        requester_user_id: &str,
    ) -> AppResult<HashMap<String, Vec<Attachment>>> {
        let rows: Vec<DesignRequestAttachmentRow> = sqlx::query_as!(
            DesignRequestAttachmentRow,
            r#"
                SELECT a.design_request_id, a.file_id, a.file_name, a.content_type, a.size_bytes, a.storage_key
                FROM design_request_attachments AS a
                WHERE a.design_request_id IN (
                    SELECT design_request_id FROM design_requests WHERE requester_user_id = ?
                )
            "#,
            requester_user_id
        )
        .fetch_all(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        let mut map: HashMap<String, Vec<Attachment>> = HashMap::new();
        for row in rows {
            let id = row.design_request_id.clone();
            map.entry(id).or_default().push(row.try_into()?);
        }
        Ok(map)
    }

    async fn fetch_deliverables_for_all(
        &self,
    ) -> AppResult<HashMap<String, Vec<Deliverable>>> {
        let rows: Vec<DesignRequestDeliverableRow> = sqlx::query_as!(
            DesignRequestDeliverableRow,
            r#"
                SELECT
                    d.deliverable_id AS "deliverable_id: SqliteUuid",
                    d.design_request_id AS "design_request_id: SqliteUuid",
                    d.file_name,
                    d.content_type,
                    d.size_bytes,
                    d.storage_key,
                    d.uploaded_by_user_id,
                    w.name AS uploaded_by_name,
                    d.uploaded_at AS "uploaded_at: chrono::DateTime<chrono::Utc>"
                FROM design_request_deliverables AS d
                JOIN design_workers AS w ON w.user_id = d.uploaded_by_user_id
                ORDER BY d.design_request_id, d.uploaded_at ASC
            "#,
        )
        .fetch_all(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        let mut map: HashMap<String, Vec<Deliverable>> = HashMap::new();
        for row in rows {
            let id = row.design_request_id.0.to_string();
            map.entry(id).or_default().push(row.try_into()?);
        }
        Ok(map)
    }

    async fn fetch_deliverables_by_requester(
        &self,
        requester_user_id: &str,
    ) -> AppResult<HashMap<String, Vec<Deliverable>>> {
        let rows: Vec<DesignRequestDeliverableRow> = sqlx::query_as!(
            DesignRequestDeliverableRow,
            r#"
                SELECT
                    d.deliverable_id AS "deliverable_id: SqliteUuid",
                    d.design_request_id AS "design_request_id: SqliteUuid",
                    d.file_name,
                    d.content_type,
                    d.size_bytes,
                    d.storage_key,
                    d.uploaded_by_user_id,
                    w.name AS uploaded_by_name,
                    d.uploaded_at AS "uploaded_at: chrono::DateTime<chrono::Utc>"
                FROM design_request_deliverables AS d
                JOIN design_workers AS w ON w.user_id = d.uploaded_by_user_id
                WHERE d.design_request_id IN (
                    SELECT design_request_id FROM design_requests WHERE requester_user_id = ?
                )
                ORDER BY d.design_request_id, d.uploaded_at ASC
            "#,
            requester_user_id
        )
        .fetch_all(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        let mut map: HashMap<String, Vec<Deliverable>> = HashMap::new();
        for row in rows {
            let id = row.design_request_id.0.to_string();
            map.entry(id).or_default().push(row.try_into()?);
        }
        Ok(map)
    }

    async fn find_deliverables(
        &self,
        design_request_id: DesignRequestId,
    ) -> AppResult<Vec<Deliverable>> {
        let design_request_id_value = SqliteUuid(design_request_id.raw());
        let deliverables: Vec<DesignRequestDeliverableRow> = sqlx::query_as!(
            DesignRequestDeliverableRow,
            r#"
                SELECT
                    d.deliverable_id AS "deliverable_id: SqliteUuid",
                    d.design_request_id AS "design_request_id: SqliteUuid",
                    d.file_name,
                    d.content_type,
                    d.size_bytes,
                    d.storage_key,
                    d.uploaded_by_user_id,
                    w.name AS uploaded_by_name,
                    d.uploaded_at AS "uploaded_at: chrono::DateTime<chrono::Utc>"
                FROM design_request_deliverables AS d
                JOIN design_workers AS w ON w.user_id = d.uploaded_by_user_id
                WHERE d.design_request_id = ?
                ORDER BY d.uploaded_at ASC
            "#,
            design_request_id_value
        )
        .fetch_all(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        deliverables.into_iter().map(TryInto::try_into).collect()
    }
}
