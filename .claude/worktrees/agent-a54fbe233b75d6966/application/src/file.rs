use std::sync::Arc;

use derive_new::new;
use kernel::model::file::{UploadedFile, command::UploadFile};
use kernel::repository::file::FileRepository;
use shared::error::AppResult;

#[derive(new)]
pub struct FileUseCase {
    file_repository: Arc<dyn FileRepository>,
}

impl FileUseCase {
    /// ファイルをアップロードする
    pub async fn upload(&self, event: UploadFile) -> AppResult<UploadedFile> {
        self.file_repository.upload(event).await
    }
}
