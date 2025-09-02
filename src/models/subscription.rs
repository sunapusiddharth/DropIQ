use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use validator::Validate;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum SubscriptionTier {
    Free,
    Basic,
    Premium,
    Enterprise,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum SubscriptionStatus {
    Active,
    Inactive,
    Cancelled,
    Expired,
    Pending,
}

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct Subscription {
    pub id: Uuid,
    pub user_id: Uuid,
    pub tier: SubscriptionTier,
    pub status: SubscriptionStatus,
    pub current_period_start: DateTime<Utc>,
    pub current_period_end: DateTime<Utc>,
    pub cancel_at_period_end: bool,
    pub price: i32,
    pub currency: String,
    pub payment_gateway_id: String,
    pub payment_method: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct CreateSubscriptionRequest {
    pub tier: SubscriptionTier,
    pub payment_method: String,
    pub payment_gateway_id: String,
}

#[derive(Debug, Serialize, Deserialize, Validate, Clone)]
pub struct UpdateSubscriptionRequest {
    pub tier: Option<SubscriptionTier>,
    pub cancel_at_period_end: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SubscriptionInvoice {
    pub id: Uuid,
    pub subscription_id: Uuid,
    pub amount: i32,
    pub currency: String,
    pub status: String,
    pub payment_gateway_id: String,
    pub created_at: DateTime<Utc>,
    pub paid_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SubscriptionStats {
    pub total_revenue: i64,
    pub active_subscriptions: i64,
    pub monthly_recurring_revenue: i64,
    pub churn_rate: f64,
}

impl SubscriptionTier {
    pub fn storage_limit(&self) -> i64 {
        match self {
            SubscriptionTier::Free => 10 * 1024 * 1024 * 1024, // 10GB
            SubscriptionTier::Basic => 100 * 1024 * 1024 * 1024, // 100GB
            SubscriptionTier::Premium => 1024 * 1024 * 1024 * 1024, // 1TB
            SubscriptionTier::Enterprise => 5 * 1024 * 1024 * 1024 * 1024, // 5TB
        }
    }
    
    pub fn cost(&self) -> i32 {
        match self {
            SubscriptionTier::Free => 0,
            SubscriptionTier::Basic => 299, // ₹299/month
            SubscriptionTier::Premium => 999, // ₹999/month
            SubscriptionTier::Enterprise => 4999, // ₹4999/month
        }
    }
    
    pub fn max_file_size(&self) -> i64 {
        match self {
            SubscriptionTier::Free => 100 * 1024 * 1024, // 100MB
            SubscriptionTier::Basic => 2 * 1024 * 1024 * 1024, // 2GB
            SubscriptionTier::Premium => 10 * 1024 * 1024 * 1024, // 10GB
            SubscriptionTier::Enterprise => 50 * 1024 * 1024 * 1024, // 50GB
        }
    }
}