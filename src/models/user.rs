use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use validator::Validate;

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct User {
    pub id: Uuid,
    #[validate(email)]
    pub email: String,
    #[serde(skip_serializing)]
    pub auth0_id: String,
    pub storage_used: i64,
    pub storage_limit: i64,
    pub tier: SubscriptionTier,
    pub ip_address: Option<String>,
    pub last_login: DateTime<Utc>,
    pub is_active: bool,
    pub two_factor_enabled: bool,
    pub login_attempts: i32,
    pub last_login_attempt: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct UserStats {
    pub total_users: i64,
    pub active_users: i64,
    pub storage_used: i64,
    pub storage_capacity: i64,
    pub average_files_per_user: f64,
}

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct CreateUserRequest {
    #[validate(email)]
    pub email: String,
    pub auth0_id: String,
}

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct UpdateUserRequest {
    pub tier: Option<SubscriptionTier>,
    pub is_active: Option<bool>,
    pub two_factor_enabled: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LoginHistory {
    pub id: Uuid,
    pub user_id: Uuid,
    pub ip_address: String,
    pub user_agent: String,
    pub success: bool,
    pub created_at: DateTime<Utc>,
}