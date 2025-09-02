use super::StorageBackend;
use async_trait::async_trait;
use bytes::Bytes;
use reqwest::{header, Client, StatusCode};
use serde::{Deserialize, Serialize};
use std::io::{Error, ErrorKind, Result as IoResult};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
struct TeraboxUploadResponse {
    file_id: String,
    upload_url: Option<String>,
    // Other fields that might be returned by Terabox API
}

#[derive(Debug, Serialize, Deserialize)]
struct TeraboxListResponse {
    files: Vec<TeraboxFile>,
    next_page_token: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct TeraboxFile {
    id: String,
    name: String,
    size: u64,
    // Other file metadata
}

pub struct TeraboxStorage {
    client: Client,
    api_key: String,
    base_url: String,
    upload_timeout: Duration,
}

impl TeraboxStorage {
    pub fn new(api_key: String, base_url: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            api_key,
            base_url,
            upload_timeout: Duration::from_secs(300), // 5 minutes for uploads
        }
    }

    fn get_auth_header(&self) -> String {
        format!("Bearer {}", self.api_key)
    }
}

#[async_trait]
impl StorageBackend for TeraboxStorage {
    async fn upload(&self, path: String, data: Bytes, encrypted: bool) -> IoResult<String> {
        // For encrypted files, we might need to handle them differently
        if encrypted {
            // Terabox might have a specific API for encrypted uploads
            let encrypted_upload_url = format!("{}/upload/encrypted", self.base_url);

            let response = self
                .client
                .post(&encrypted_upload_url)
                .header("Authorization", self.get_auth_header())
                .header("X-Encrypted", "true")
                .header(header::CONTENT_TYPE, "application/octet-stream")
                .header(header::CONTENT_LENGTH, data.len())
                .timeout(self.upload_timeout)
                .body(data)
                .send()
                .await
                .map_err(|e| Error::new(ErrorKind::Other, format!("Upload failed: {}", e)))?;

            if response.status() == StatusCode::OK {
                let upload_response: TeraboxUploadResponse =
                    response.json().await.map_err(|e| {
                        Error::new(
                            ErrorKind::Other,
                            format!("Failed to parse upload response: {}", e),
                        )
                    })?;

                Ok(upload_response.file_id)
            } else {
                let error_text = response
                    .text()
                    .await
                    .unwrap_or_else(|_| "Unknown error".to_string());

                Err(Error::new(
                    ErrorKind::Other,
                    format!(
                        "Upload failed with status {}: {}",
                        response.status(),
                        error_text
                    ),
                ))
            }
        } else {
            // Standard upload
            let upload_url = format!("{}/upload", self.base_url);

            let response = self
                .client
                .post(&upload_url)
                .header("Authorization", self.get_auth_header())
                .header(header::CONTENT_TYPE, "application/octet-stream")
                .header(header::CONTENT_LENGTH, data.len())
                .header("X-File-Path", path)
                .timeout(self.upload_timeout)
                .body(data)
                .send()
                .await
                .map_err(|e| Error::new(ErrorKind::Other, format!("Upload failed: {}", e)))?;

            if response.status() == StatusCode::OK {
                let upload_response: TeraboxUploadResponse =
                    response.json().await.map_err(|e| {
                        Error::new(
                            ErrorKind::Other,
                            format!("Failed to parse upload response: {}", e),
                        )
                    })?;

                Ok(upload_response.file_id)
            } else {
                let error_text = response
                    .text()
                    .await
                    .unwrap_or_else(|_| "Unknown error".to_string());

                Err(Error::new(
                    ErrorKind::Other,
                    format!(
                        "Upload failed with status {}: {}",
                        response.status(),
                        error_text
                    ),
                ))
            }
        }
    }

    async fn download(&self, file_id: String, encrypted: bool) -> IoResult<Bytes> {
        let download_url = format!("{}/files/{}", self.base_url, file_id);

        let mut request = self
            .client
            .get(&download_url)
            .header("Authorization", self.get_auth_header());

        if encrypted {
            request = request.header("X-Encrypted", "true");
        }

        let response = request
            .send()
            .await
            .map_err(|e| Error::new(ErrorKind::Other, format!("Download failed: {}", e)))?;

        if response.status() == StatusCode::OK {
            let data = response.bytes().await.map_err(|e| {
                Error::new(ErrorKind::Other, format!("Failed to read response: {}", e))
            })?;

            Ok(data)
        } else {
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());

            Err(Error::new(
                ErrorKind::Other,
                format!(
                    "Download failed with status {}: {}",
                    response.status(),
                    error_text
                ),
            ))
        }
    }

    async fn delete(&self, file_id: String) -> IoResult<()> {
        let delete_url = format!("{}/files/{}", self.base_url, file_id);

        let response = self
            .client
            .delete(&delete_url)
            .header("Authorization", self.get_auth_header())
            .send()
            .await
            .map_err(|e| Error::new(ErrorKind::Other, format!("Delete failed: {}", e)))?;

        if response.status() == StatusCode::OK || response.status() == StatusCode::NO_CONTENT {
            Ok(())
        } else {
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());

            Err(Error::new(
                ErrorKind::Other,
                format!(
                    "Delete failed with status {}: {}",
                    response.status(),
                    error_text
                ),
            ))
        }
    }

    async fn exists(&self, file_id: String) -> IoResult<bool> {
        let metadata_url = format!("{}/files/{}/metadata", self.base_url, file_id);

        let response = self
            .client
            .get(&metadata_url)
            .header("Authorization", self.get_auth_header())
            .send()
            .await
            .map_err(|e| Error::new(ErrorKind::Other, format!("Exists check failed: {}", e)))?;

        match response.status() {
            StatusCode::OK => Ok(true),
            StatusCode::NOT_FOUND => Ok(false),
            _ => {
                let error_text = response
                    .text()
                    .await
                    .unwrap_or_else(|_| "Unknown error".to_string());

                Err(Error::new(
                    ErrorKind::Other,
                    format!(
                        "Exists check failed with status {}: {}",
                        response.status(),
                        error_text
                    ),
                ))
            }
        }
    }

    async fn list(&self, prefix: String) -> IoResult<Vec<String>> {
        let mut all_files = Vec::new();
        let mut next_page_token: Option<String> = None;

        loop {
            let mut list_url = format!("{}/files?prefix={}", self.base_url, prefix);

            if let Some(token) = next_page_token {
                list_url.push_str(&format!("&pageToken={}", token));
            }

            let response = self
                .client
                .get(&list_url)
                .header("Authorization", self.get_auth_header())
                .send()
                .await
                .map_err(|e| Error::new(ErrorKind::Other, format!("List failed: {}", e)))?;

            if response.status() == StatusCode::OK {
                let list_response: TeraboxListResponse = response.json().await.map_err(|e| {
                    Error::new(
                        ErrorKind::Other,
                        format!("Failed to parse list response: {}", e),
                    )
                })?;

                // Extract file IDs from the response
                let file_ids = list_response
                    .files
                    .into_iter()
                    .map(|file| file.id)
                    .collect::<Vec<String>>();

                all_files.extend(file_ids);

                // Check if there are more pages
                next_page_token = list_response.next_page_token;
                if next_page_token.is_none() {
                    break;
                }
            } else {
                let error_text = response
                    .text()
                    .await
                    .unwrap_or_else(|_| "Unknown error".to_string());

                return Err(Error::new(
                    ErrorKind::Other,
                    format!(
                        "List failed with status {}: {}",
                        response.status(),
                        error_text
                    ),
                ));
            }
        }

        Ok(all_files)
    }
}
