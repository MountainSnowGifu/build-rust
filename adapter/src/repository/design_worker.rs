use std::collections::HashMap;

use async_trait::async_trait;
use derive_new::new;

use crate::database::ConnectionPool;
use crate::database::model::design_worker::DesignWorkerRow;
use kernel::model::design_worker::DesignWorker;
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

        if rows.is_empty() {
            return Ok(vec![]);
        }

        // 全スキルを1クエリで取得し Rust 側でグルーピングして N+1 を回避する
        let skill_rows = sqlx::query!(
            r#"SELECT user_id, skill FROM design_worker_skills ORDER BY user_id, skill ASC"#
        )
        .fetch_all(self.db.inner_ref())
        .await
        .map_err(AppError::SpecificOperationError)?;

        let mut skills_map: HashMap<String, Vec<String>> = HashMap::new();
        for r in skill_rows {
            skills_map.entry(r.user_id).or_default().push(r.skill);
        }

        rows.into_iter()
            .map(|row| {
                let skills = skills_map.remove(&row.user_id).unwrap_or_default();
                row.into_design_worker(skills)
            })
            .collect()
    }

}

