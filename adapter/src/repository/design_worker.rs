use async_trait::async_trait;
use derive_new::new;

use crate::database::ConnectionPool;
use crate::database::model::design_worker::DesignWorkerRow;
use kernel::model::design_worker::{DesignWorker, DesignWorkerId};
use kernel::repository::design_worker::DesignWorkerRepository;
use shared::error::{AppError, AppResult};

#[derive(new)]
pub struct DesignWorkerRepositoryImpl {
    db: ConnectionPool,
}

#[async_trait]
impl DesignWorkerRepository for DesignWorkerRepositoryImpl {
    async fn find_all(&self) -> AppResult<Vec<DesignWorker>> {
        let rows: Vec<DesignWorkerRow> = sqlx::query_as!(
            DesignWorkerRow,
            r#"
                SELECT
                    user_id,
                    employee_id,
                    name,
                    department,
                    role,
                    active AS "active: bool",
                    availability,
                    assigned_request_count
                FROM design_workers
                ORDER BY created_at ASC
            "#,
        )
        .fetch_all(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        let mut design_workers = Vec::with_capacity(rows.len());
        for row in rows {
            let skills = self.find_skills(&row.user_id).await?;
            design_workers.push(row.into_design_worker(skills)?);
        }

        Ok(design_workers)
    }

    /// 担当中リクエスト数をデクリメントする (Critical 1)
    async fn decrement_assigned_count(&self, worker_id: DesignWorkerId) -> AppResult<()> {
        let user_id = worker_id.into_inner();
        sqlx::query!(
            r#"UPDATE design_workers SET assigned_request_count = assigned_request_count - 1 WHERE user_id = ?"#,
            user_id
        )
        .execute(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;
        Ok(())
    }

    /// 担当中リクエスト数をインクリメントする (Critical 1)
    async fn increment_assigned_count(&self, worker_id: DesignWorkerId) -> AppResult<()> {
        let user_id = worker_id.into_inner();
        sqlx::query!(
            r#"UPDATE design_workers SET assigned_request_count = assigned_request_count + 1 WHERE user_id = ?"#,
            user_id
        )
        .execute(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;
        Ok(())
    }
}

impl DesignWorkerRepositoryImpl {
    async fn find_skills(&self, user_id: &str) -> AppResult<Vec<String>> {
        let skills = sqlx::query_scalar!(
            r#"
                SELECT skill
                FROM design_worker_skills
                WHERE user_id = ?
                ORDER BY skill ASC
            "#,
            user_id
        )
        .fetch_all(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        Ok(skills)
    }
}
