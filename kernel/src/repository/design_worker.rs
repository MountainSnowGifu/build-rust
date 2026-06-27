use async_trait::async_trait;
use shared::error::AppResult;

use crate::model::design_worker::{DesignWorker, DesignWorkerId};

#[mockall::automock]
#[async_trait]
pub trait DesignWorkerRepository: Send + Sync {
    async fn find_all(&self) -> AppResult<Vec<DesignWorker>>;
    /// 担当中リクエスト数をデクリメントする (Critical 1: 集約境界をまたぐ操作をアプリ層経由で行う)
    async fn decrement_assigned_count(&self, worker_id: DesignWorkerId) -> AppResult<()>;
    /// 担当中リクエスト数をインクリメントする
    async fn increment_assigned_count(&self, worker_id: DesignWorkerId) -> AppResult<()>;
}
