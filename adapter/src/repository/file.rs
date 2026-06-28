use async_trait::async_trait;
use chrono::Utc;
use derive_new::new;
use kernel::model::file::{UploadedFile, command::UploadFile};
use kernel::model::id::FileId;
use kernel::repository::file::FileRepository;
use shared::error::{AppError, AppResult};

#[derive(new)]
pub struct FileRepositoryImpl {}

#[async_trait]
impl FileRepository for FileRepositoryImpl {
    async fn upload(&self, event: UploadFile) -> AppResult<UploadedFile> {
        let UploadFile {
            file_name,
            content_type,
            data,
        } = event;

        let file_id = FileId::new();
        let size_bytes = data.len() as i64;
        let safe_name = std::path::Path::new(&file_name)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file");
        let storage_key = format!("data/files/{file_id}_{safe_name}");

        self.save(storage_key.clone(), data).await?;

        Ok(UploadedFile {
            id: file_id,
            file_name,
            content_type,
            size_bytes,
            storage_key,
            uploaded_at: Utc::now(),
        })
    }

    /// ファイルを指定のキーで保存する (High 5)
    async fn save(&self, storage_key: String, data: Vec<u8>) -> AppResult<()> {
        if let Some(dir) = std::path::Path::new(&storage_key).parent() {
            tokio::fs::create_dir_all(dir)
                .await
                .map_err(|e| AppError::ConversionEntityError(e.to_string()))?;
        }
        tokio::fs::write(&storage_key, &data)
            .await
            .map_err(|e| AppError::ConversionEntityError(e.to_string()))?;
        Ok(())
    }

    /// ファイルを削除する。ファイルが存在しない場合は無視する (High 5)
    async fn delete(&self, storage_key: String) -> AppResult<()> {
        if let Err(e) = tokio::fs::remove_file(&storage_key).await {
            if e.kind() != std::io::ErrorKind::NotFound {
                return Err(AppError::ConversionEntityError(e.to_string()));
            }
        }
        Ok(())
    }
}
