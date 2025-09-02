use crate::error::AppError;
use crate::models::file::{File, CreateFileRequest, UpdateFileRequest, FileListResponse, MoveFileRequest};
use crate::storage::StorageBackend;
use crate::services::user_service::UserService;
use uuid::Uuid;
use chrono::Utc;
use std::sync::Arc;

pub struct FileService {
    user_service: Arc<UserService>,
    storage_backend: Arc<dyn StorageBackend>,
}

impl FileService {
    pub fn new(user_service: Arc<UserService>, storage_backend: Arc<dyn StorageBackend>) -> Self {
        Self {
            user_service,
            storage_backend,
        }
    }
    
    pub async fn create_file(&self, user_id: Uuid, request: CreateFileRequest) -> Result<File, AppError> {
        // Check user storage limit
        let user = self.user_service.get_user(user_id).await?;
        if user.storage_used >= user.storage_limit {
            return Err(AppError::StorageLimitExceeded);
        }
        
        let file_path = self.generate_file_path(user_id, &request.name);
        
        let mut conn = self.user_service.pool.get().await?;
        
        let file = sqlx::query_as!(
            File,
            r#"
            INSERT INTO files (id, user_id, name, path, size, mime_type, storage_provider, 
                             storage_id, encrypted, parent_id, is_folder, version, 
                             checksum, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            RETURNING *
            "#,
            Uuid::new_v4(),
            user_id,
            request.name,
            file_path,
            0,
            "application/octet-stream",
            "local",
            Uuid::new_v4().to_string(),
            request.encrypted,
            request.parent_id,
            request.is_folder,
            1,
            "",
            Utc::now(),
            Utc::now()
        )
        .fetch_one(&mut *conn)
        .await?;
        
        Ok(file)
    }
    
    pub async fn get_file(&self, file_id: Uuid, user_id: Uuid) -> Result<File, AppError> {
        let mut conn = self.user_service.pool.get().await?;
        
        let file = sqlx::query_as!(
            File,
            "SELECT * FROM files WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL",
            file_id,
            user_id
        )
        .fetch_one(&mut *conn)
        .await?;
        
        Ok(file)
    }
    
    pub async fn list_files(&self, user_id: Uuid, parent_id: Option<Uuid>, page: i32, page_size: i32) -> Result<FileListResponse, AppError> {
        let mut conn = self.user_service.pool.get().await?;
        let offset = (page - 1) * page_size;
        
        let files = sqlx::query_as!(
            File,
            r#"
            SELECT * FROM files 
            WHERE user_id = $1 AND parent_id = $2 AND deleted_at IS NULL
            ORDER BY created_at DESC
            LIMIT $3 OFFSET $4
            "#,
            user_id,
            parent_id,
            page_size as i64,
            offset as i64
        )
        .fetch_all(&mut *conn)
        .await?;
        
        let total_count = sqlx::query!(
            "SELECT COUNT(*) as count FROM files WHERE user_id = $1 AND parent_id = $2 AND deleted_at IS NULL",
            user_id,
            parent_id
        )
        .fetch_one(&mut *conn)
        .await?
        .count
        .unwrap_or(0);
        
        Ok(FileListResponse {
            files,
            total_count,
            current_page: page,
            total_pages: (total_count as f64 / page_size as f64).ceil() as i32,
        })
    }
    
    pub async fn update_file(&self, file_id: Uuid, user_id: Uuid, request: UpdateFileRequest) -> Result<File, AppError> {
        let mut conn = self.user_service.pool.get().await?;
        
        let file = sqlx::query_as!(
            File,
            r#"
            UPDATE files 
            SET name = COALESCE($1, name),
                parent_id = COALESCE($2, parent_id),
                updated_at = $3
            WHERE id = $4 AND user_id = $5 AND deleted_at IS NULL
            RETURNING *
            "#,
            request.name,
            request.parent_id,
            Utc::now(),
            file_id,
            user_id
        )
        .fetch_one(&mut *conn)
        .await?;
        
        Ok(file)
    }
    
    pub async fn delete_file(&self, file_id: Uuid, user_id: Uuid) -> Result<(), AppError> {
        let mut conn = self.user_service.pool.get().await?;
        
        let file = self.get_file(file_id, user_id).await?;
        
        // Delete from storage backend
        self.storage_backend.delete(file.storage_id).await?;
        
        // Soft delete from database
        sqlx::query!(
            "UPDATE files SET deleted_at = $1 WHERE id = $2 AND user_id = $3",
            Utc::now(),
            file_id,
            user_id
        )
        .execute(&mut *conn)
        .await?;
        
        // Update user storage usage
        self.user_service.update_storage_usage(user_id, -file.size).await?;
        
        Ok(())
    }
    
    pub async fn move_files(&self, user_id: Uuid, request: MoveFileRequest) -> Result<(), AppError> {
        let mut conn = self.user_service.pool.get().await?;
        let mut tx = conn.begin().await?;
        
        for file_id in request.file_ids {
            sqlx::query!(
                "UPDATE files SET parent_id = $1, updated_at = $2 WHERE id = $3 AND user_id = $4",
                request.target_folder_id,
                Utc::now(),
                file_id,
                user_id
            )
            .execute(&mut *tx)
            .await?;
        }
        
        tx.commit().await?;
        
        Ok(())
    }
    
    fn generate_file_path(&self, user_id: Uuid, file_name: &str) -> String {
        format!("users/{}/files/{}", user_id, file_name)
    }
}