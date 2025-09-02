#[cfg(test)]
mod storage_interface_tests {
    use super::*;
    use terabox_storage::storage::StorageBackend;
    use terabox_storage::storage::local::LocalStorage;
    use test_utils::create_test_data;
    use bytes::Bytes;
    use tempfile::tempdir;
    use std::path::Path;

    #[tokio::test]
    async fn test_local_storage_operations() {
        // Create a temporary directory for testing
        let temp_dir = tempdir().unwrap();
        let storage_path = temp_dir.path().to_path_buf();
        
        // Create local storage instance
        let storage = LocalStorage::new(storage_path.clone());
        
        // Test data
        let test_data = create_test_data();
        let test_path = "test/file.txt".to_string();
        
        // Test upload
        let file_id = storage.upload(test_path.clone(), test_data.clone(), false)
            .await
            .unwrap();
            
        // Verify file exists
        assert!(storage.exists(file_id.clone()).await.unwrap());
        
        // Test download
        let downloaded_data = storage.download(file_id.clone(), false)
            .await
            .unwrap();
            
        assert_eq!(test_data, downloaded_data);
        
        // Test list
        let files = storage.list("test/".to_string()).await.unwrap();
        assert!(files.contains(&file_id));
        
        // Test delete
        storage.delete(file_id.clone()).await.unwrap();
        
        // Verify file no longer exists
        assert!(!storage.exists(file_id).await.unwrap());
    }

    #[tokio::test]
    async fn test_local_storage_encrypted_operations() {
        // Create a temporary directory for testing
        let temp_dir = tempdir().unwrap();
        let storage_path = temp_dir.path().to_path_buf();
        
        // Create local storage instance
        let storage = LocalStorage::new(storage_path.clone());
        
        // Test data
        let test_data = create_test_data();
        let test_path = "test/encrypted.txt".to_string();
        
        // Test upload with encryption
        let file_id = storage.upload(test_path.clone(), test_data.clone(), true)
            .await
            .unwrap();
            
        // Verify file exists
        assert!(storage.exists(file_id.clone()).await.unwrap());
        
        // Test download with encryption
        let downloaded_data = storage.download(file_id.clone(), true)
            .await
            .unwrap();
            
        assert_eq!(test_data, downloaded_data);
    }

    #[tokio::test]
    async fn test_local_storage_nonexistent_file() {
        // Create a temporary directory for testing
        let temp_dir = tempdir().unwrap();
        let storage_path = temp_dir.path().to_path_buf();
        
        // Create local storage instance
        let storage = LocalStorage::new(storage_path.clone());
        
        // Test operations on nonexistent file
        assert!(!storage.exists("nonexistent".to_string()).await.unwrap());
        
        // Download should fail
        let result = storage.download("nonexistent".to_string(), false).await;
        assert!(result.is_err());
        
        // Delete should fail
        let result = storage.delete("nonexistent".to_string()).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_local_storage_empty_list() {
        // Create a temporary directory for testing
        let temp_dir = tempdir().unwrap();
        let storage_path = temp_dir.path().to_path_buf();
        
        // Create local storage instance
        let storage = LocalStorage::new(storage_path.clone());
        
        // Test listing empty directory
        let files = storage.list("nonexistent/".to_string()).await.unwrap();
        assert!(files.is_empty());
    }

    #[tokio::test]
    async fn test_local_storage_large_file() {
        // Create a temporary directory for testing
        let temp_dir = tempdir().unwrap();
        let storage_path = temp_dir.path().to_path_buf();
        
        // Create local storage instance
        let storage = LocalStorage::new(storage_path.clone());
        
        // Create large test data (1MB)
        let mut large_data = Vec::with_capacity(1024 * 1024);
        for i in 0..1024 * 1024 {
            large_data.push((i % 256) as u8);
        }
        let large_data = Bytes::from(large_data);
        
        let test_path = "test/large.bin".to_string();
        
        // Test upload
        let file_id = storage.upload(test_path.clone(), large_data.clone(), false)
            .await
            .unwrap();
            
        // Test download
        let downloaded_data = storage.download(file_id.clone(), false)
            .await
            .unwrap();
            
        assert_eq!(large_data, downloaded_data);
    }
}