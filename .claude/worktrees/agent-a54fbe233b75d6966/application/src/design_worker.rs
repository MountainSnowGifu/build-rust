use std::sync::Arc;

use derive_new::new;
use kernel::model::design_worker::DesignWorker;
use kernel::repository::design_worker::DesignWorkerRepository;
use shared::error::AppResult;

#[derive(new)]
pub struct DesignWorkerUseCase {
    design_worker_repository: Arc<dyn DesignWorkerRepository>,
}

impl DesignWorkerUseCase {
    /// 設計担当者の一覧を取得する
    pub async fn list(&self) -> AppResult<Vec<DesignWorker>> {
        self.design_worker_repository.find_all().await
    }
}
