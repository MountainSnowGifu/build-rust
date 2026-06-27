use chrono::{DateTime, Utc};
use kernel::model::{file::UploadedFile, id::FileId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileResponse {
    pub file_id: FileId,
    pub file_name: String,
    pub content_type: String,
    pub size_bytes: i64,
    pub storage_key: String,
    pub uploaded_at: DateTime<Utc>,
}

impl From<UploadedFile> for FileResponse {
    fn from(value: UploadedFile) -> Self {
        let UploadedFile {
            id,
            file_name,
            content_type,
            size_bytes,
            storage_key,
            uploaded_at,
        } = value;
        Self {
            file_id: id,
            file_name,
            content_type,
            size_bytes,
            storage_key,
            uploaded_at,
        }
    }
}
