#[cfg(test)]
mod terabox_tests {
    use super::*;
    use mockito::{mock, server_url, Matcher};
    use serde_json::json;
    use bytes::Bytes;
    use std::time::Duration;

    #[tokio::test]
    async fn test_upload_success() {
        // Setup mock server
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock successful upload response
        let upload_mock = server.mock("POST", "/upload")
            .match_header("Authorization", "Bearer test-api-key")
            .match_header("Content-Type", "application/octet-stream")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(r#"{"file_id": "test-file-123"}"#)
            .create_async()
            .await;
            
        // Create TeraboxStorage instance
        let storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        
        // Test data
        let test_data = Bytes::from("test file content");
        let test_path = "test/file.txt".to_string();
        
        // Call upload method
        let result = storage.upload(test_path, test_data, false).await;
        
        // Verify results
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "test-file-123");
        
        // Verify mock was called
        upload_mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_upload_encrypted() {
        // Setup mock server
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock successful encrypted upload response
        let upload_mock = server.mock("POST", "/upload/encrypted")
            .match_header("Authorization", "Bearer test-api-key")
            .match_header("X-Encrypted", "true")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(r#"{"file_id": "encrypted-file-456"}"#)
            .create_async()
            .await;
            
        // Create TeraboxStorage instance
        let storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        
        // Test data
        let test_data = Bytes::from("encrypted test content");
        let test_path = "test/encrypted.txt".to_string();
        
        // Call upload method with encrypted flag
        let result = storage.upload(test_path, test_data, true).await;
        
        // Verify results
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "encrypted-file-456");
        
        // Verify mock was called
        upload_mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_upload_failure() {
        // Setup mock server
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock server error response
        let upload_mock = server.mock("POST", "/upload")
            .with_status(500)
            .with_body("Internal server error")
            .create_async()
            .await;
            
        // Create TeraboxStorage instance
        let storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        
        // Test data
        let test_data = Bytes::from("test file content");
        let test_path = "test/file.txt".to_string();
        
        // Call upload method
        let result = storage.upload(test_path, test_data, false).await;
        
        // Verify error is returned
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Upload failed"));
        
        // Verify mock was called
        upload_mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_upload_timeout() {
        // Setup mock server with delay
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock slow response
        let upload_mock = server.mock("POST", "/upload")
            .with_status(200)
            .with_body(r#"{"file_id": "test-file-123"}"#)
            .with_delay(Duration::from_secs(10)) // 10 second delay
            .create_async()
            .await;
            
        // Create TeraboxStorage with shorter timeout
        let mut storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        storage.upload_timeout = Duration::from_secs(1); // 1 second timeout
        
        // Test data
        let test_data = Bytes::from("test file content");
        let test_path = "test/file.txt".to_string();
        
        // Call upload method
        let result = storage.upload(test_path, test_data, false).await;
        
        // Verify timeout error is returned
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Upload failed"));
        
        // Verify mock was called (even though it timed out)
        upload_mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_download_success() {
        // Setup mock server
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock successful download response
        let download_mock = server.mock("GET", "/files/test-file-123")
            .match_header("Authorization", "Bearer test-api-key")
            .with_status(200)
            .with_body("test file content")
            .create_async()
            .await;
            
        // Create TeraboxStorage instance
        let storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        
        // Call download method
        let result = storage.download("test-file-123".to_string(), false).await;
        
        // Verify results
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Bytes::from("test file content"));
        
        // Verify mock was called
        download_mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_download_encrypted() {
        // Setup mock server
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock successful encrypted download response
        let download_mock = server.mock("GET", "/files/encrypted-file-456")
            .match_header("Authorization", "Bearer test-api-key")
            .match_header("X-Encrypted", "true")
            .with_status(200)
            .with_body("encrypted content")
            .create_async()
            .await;
            
        // Create TeraboxStorage instance
        let storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        
        // Call download method with encrypted flag
        let result = storage.download("encrypted-file-456".to_string(), true).await;
        
        // Verify results
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Bytes::from("encrypted content"));
        
        // Verify mock was called
        download_mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_download_not_found() {
        // Setup mock server
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock 404 response
        let download_mock = server.mock("GET", "/files/nonexistent-file")
            .with_status(404)
            .with_body("File not found")
            .create_async()
            .await;
            
        // Create TeraboxStorage instance
        let storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        
        // Call download method
        let result = storage.download("nonexistent-file".to_string(), false).await;
        
        // Verify error is returned
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Download failed"));
        
        // Verify mock was called
        download_mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_delete_success() {
        // Setup mock server
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock successful delete response
        let delete_mock = server.mock("DELETE", "/files/test-file-123")
            .match_header("Authorization", "Bearer test-api-key")
            .with_status(200)
            .create_async()
            .await;
            
        // Create TeraboxStorage instance
        let storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        
        // Call delete method
        let result = storage.delete("test-file-123".to_string()).await;
        
        // Verify success
        assert!(result.is_ok());
        
        // Verify mock was called
        delete_mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_delete_not_found() {
        // Setup mock server
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock 404 response
        let delete_mock = server.mock("DELETE", "/files/nonexistent-file")
            .with_status(404)
            .with_body("File not found")
            .create_async()
            .await;
            
        // Create TeraboxStorage instance
        let storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        
        // Call delete method
        let result = storage.delete("nonexistent-file".to_string()).await;
        
        // Verify error is returned
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Delete failed"));
        
        // Verify mock was called
        delete_mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_exists_found() {
        // Setup mock server
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock successful metadata response
        let exists_mock = server.mock("GET", "/files/test-file-123/metadata")
            .match_header("Authorization", "Bearer test-api-key")
            .with_status(200)
            .create_async()
            .await;
            
        // Create TeraboxStorage instance
        let storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        
        // Call exists method
        let result = storage.exists("test-file-123".to_string()).await;
        
        // Verify file exists
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), true);
        
        // Verify mock was called
        exists_mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_exists_not_found() {
        // Setup mock server
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock 404 response
        let exists_mock = server.mock("GET", "/files/nonexistent-file/metadata")
            .with_status(404)
            .create_async()
            .await;
            
        // Create TeraboxStorage instance
        let storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        
        // Call exists method
        let result = storage.exists("nonexistent-file".to_string()).await;
        
        // Verify file doesn't exist
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), false);
        
        // Verify mock was called
        exists_mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_exists_error() {
        // Setup mock server
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock server error
        let exists_mock = server.mock("GET", "/files/test-file-123/metadata")
            .with_status(500)
            .with_body("Internal server error")
            .create_async()
            .await;
            
        // Create TeraboxStorage instance
        let storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        
        // Call exists method
        let result = storage.exists("test-file-123".to_string()).await;
        
        // Verify error is returned
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Exists check failed"));
        
        // Verify mock was called
        exists_mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_list_success() {
        // Setup mock server
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock successful list response
        let list_response = json!({
            "files": [
                {"id": "file1", "name": "file1.txt", "size": 100},
                {"id": "file2", "name": "file2.txt", "size": 200}
            ],
            "next_page_token": null
        });
        
        let list_mock = server.mock("GET", "/files?prefix=test/")
            .match_header("Authorization", "Bearer test-api-key")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(list_response.to_string())
            .create_async()
            .await;
            
        // Create TeraboxStorage instance
        let storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        
        // Call list method
        let result = storage.list("test/".to_string()).await;
        
        // Verify results
        assert!(result.is_ok());
        let files = result.unwrap();
        assert_eq!(files.len(), 2);
        assert!(files.contains(&"file1".to_string()));
        assert!(files.contains(&"file2".to_string()));
        
        // Verify mock was called
        list_mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_list_with_pagination() {
        // Setup mock server
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock first page response
        let page1_response = json!({
            "files": [
                {"id": "file1", "name": "file1.txt", "size": 100},
                {"id": "file2", "name": "file2.txt", "size": 200}
            ],
            "next_page_token": "page2"
        });
        
        let page1_mock = server.mock("GET", "/files?prefix=test/")
            .match_header("Authorization", "Bearer test-api-key")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(page1_response.to_string())
            .create_async()
            .await;
            
        // Mock second page response
        let page2_response = json!({
            "files": [
                {"id": "file3", "name": "file3.txt", "size": 300},
                {"id": "file4", "name": "file4.txt", "size": 400}
            ],
            "next_page_token": null
        });
        
        let page2_mock = server.mock("GET", "/files?prefix=test/&pageToken=page2")
            .match_header("Authorization", "Bearer test-api-key")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(page2_response.to_string())
            .create_async()
            .await;
            
        // Create TeraboxStorage instance
        let storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        
        // Call list method
        let result = storage.list("test/".to_string()).await;
        
        // Verify results
        assert!(result.is_ok());
        let files = result.unwrap();
        assert_eq!(files.len(), 4);
        assert!(files.contains(&"file1".to_string()));
        assert!(files.contains(&"file2".to_string()));
        assert!(files.contains(&"file3".to_string()));
        assert!(files.contains(&"file4".to_string()));
        
        // Verify mocks were called
        page1_mock.assert_async().await;
        page2_mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_list_error() {
        // Setup mock server
        let mut server = mockito::Server::new_async().await;
        let base_url = server.url();
        
        // Mock server error
        let list_mock = server.mock("GET", "/files?prefix=test/")
            .with_status(500)
            .with_body("Internal server error")
            .create_async()
            .await;
            
        // Create TeraboxStorage instance
        let storage = TeraboxStorage::new("test-api-key".to_string(), base_url);
        
        // Call list method
        let result = storage.list("test/".to_string()).await;
        
        // Verify error is returned
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("List failed"));
        
        // Verify mock was called
        list_mock.assert_async().await;
    }
}