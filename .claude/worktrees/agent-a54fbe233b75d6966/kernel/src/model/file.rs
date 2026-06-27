use chrono::{DateTime, Utc};

use crate::model::id::FileId;

#[derive(Debug, Clone)]
pub struct UploadedFile {
    pub id: FileId,
    pub file_name: String,
    pub content_type: String,
    pub size_bytes: i64,
    pub storage_key: String,
    pub uploaded_at: DateTime<Utc>,
}

pub mod command {
    pub struct UploadFile {
        pub file_name: String,
        pub content_type: String,
        pub data: Vec<u8>,
    }
}
