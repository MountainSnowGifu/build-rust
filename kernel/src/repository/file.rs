use async_trait::async_trait;
use shared::error::AppResult;

use crate::model::file::{UploadedFile, command::UploadFile};

#[mockall::automock]
#[async_trait]
pub trait FileRepository: Send + Sync {
    async fn upload(&self, event: UploadFile) -> AppResult<UploadedFile>;
    /// ファイルを指定のキーで保存する (High 5: design_request リポジトリからファイルI/Oを分離)
    async fn save(&self, storage_key: String, data: Vec<u8>) -> AppResult<()>;
    /// ファイルを削除する。ファイルが存在しない場合は無視する。
    async fn delete(&self, storage_key: String) -> AppResult<()>;
}
