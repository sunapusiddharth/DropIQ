use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use validator::Validate;

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct Share {
    pub id: Uuid,
    pub file_id: Uuid,
    pub user_id: Uuid,
    pub token: String,
    pub share_type: ShareType,
    pub permissions: SharePermissions,
    pub expires_at: Option<DateTime<Utc>>,
    pub password: Option<String>,
    pub download_count: i32,
    pub max_downloads: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum ShareType {
    Link,
    Email,
    Social(SocialPlatform),
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum SocialPlatform {
    WhatsApp,
    Facebook,
    Twitter,
    LinkedIn,
    Telegram,
    Reddit,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum SharePermissions {
    View,
    Download,
    Edit,
}

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct CreateShareRequest {
    pub file_id: Uuid,
    pub share_type: ShareType,
    pub permissions: SharePermissions,
    pub expires_at: Option<DateTime<Utc>>,
    pub password: Option<String>,
    pub max_downloads: Option<i32>,
    pub recipients: Option<Vec<String>>, // For email shares
}

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct ShareRecipient {
    pub id: Uuid,
    pub share_id: Uuid,
    pub email: String,
    pub accessed_at: Option<DateTime<Utc>>,
    pub access_count: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct ShareActivity {
    pub id: Uuid,
    pub share_id: Uuid,
    pub action: String,
    pub user_agent: Option<String>,
    pub ip_address: Option<String>,
    pub recipient_email: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct ShareStats {
    pub total_shares: i64,
    pub total_views: i64,
    pub total_downloads: i64,
    pub popular_shares: Vec<Share>,
}