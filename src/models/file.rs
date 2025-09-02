use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use validator::Validate;

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct File {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub path: String,
    pub size: i64,
    pub mime_type: String,
    pub storage_provider: String,
    pub storage_id: String,
    pub encrypted: bool,
    pub parent_id: Option<Uuid>,
    pub is_folder: bool,
    pub version: i32,
    pub checksum: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct CreateFileRequest {
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    pub parent_id: Option<Uuid>,
    pub is_folder: bool,
    pub encrypted: bool,
}

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct UpdateFileRequest {
    #[validate(length(min = 1, max = 255))]
    pub name: Option<String>,
    pub parent_id: Option<Uuid>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileUploadResponse {
    pub file_id: Uuid,
    pub upload_url: Option<String>,
    pub chunk_size: Option<i64>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileDownloadResponse {
    pub download_url: String,
    pub expires_at: DateTime<Utc>,
    pub file_name: String,
    pub file_size: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileListResponse {
    pub files: Vec<File>,
    pub total_count: i64,
    pub current_page: i32,
    pub total_pages: i32,
}

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct MoveFileRequest {
    pub file_ids: Vec<Uuid>,
    pub target_folder_id: Uuid,
}