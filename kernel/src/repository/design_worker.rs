use async_trait::async_trait;
use shared::error::AppResult;

use crate::model::design_worker::DesignWorker;

#[mockall::automock]
#[async_trait]
pub trait DesignWorkerRepository: Send + Sync {
    async fn find_all(&self) -> AppResult<Vec<DesignWorker>>;
}
