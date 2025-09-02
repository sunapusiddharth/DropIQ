use async_trait::async_trait;
use bytes::Bytes;
use std::io::Result as IoResult;

#[async_trait]
pub trait StorageBackend: Send + Sync {
    async fn upload(&self, path: String, data: Bytes, encrypted: bool) -> IoResult<String>;
    async fn download(&self, path: String, encrypted: bool) -> IoResult<Bytes>;
    async fn delete(&self, path: String) -> IoResult<()>;
    async fn exists(&self, path: String) -> IoResult<bool>;
    async fn list(&self, prefix: String) -> IoResult<Vec<String>>;
}

// Terabox implementation
pub mod terabox;
// Local filesystem implementation for home lab
pub mod local;
