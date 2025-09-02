use crate::error::AppError;
use crate::models::subscription::{Subscription, CreateSubscriptionRequest, SubscriptionInvoice};
use reqwest::Client;
use uuid::Uuid;
use chrono::{Utc, Duration};
use serde_json::json;

pub struct PaymentService {
    client: Client,
    razorpay_key_id: String,
    razorpay_key_secret: String,
    webhook_secret: String,
}

impl PaymentService {
    pub fn new(razorpay_key_id: String, razorpay_key_secret: String, webhook_secret: String) -> Self {
        Self {
            client: Client::new(),
            razorpay_key_id,
            razorpay_key_secret,
            webhook_secret,
        }
    }
    
    pub async fn create_subscription(&self, user_id: Uuid, request: CreateSubscriptionRequest) -> Result<Subscription, AppError> {
        // Create order in Razorpay
        let order_response = self.create_razorpay_order(&request).await?;
        
        let mut conn = self.pool.get().await?;
        
        let subscription = sqlx::query_as!(
            Subscription,
            r#"
            INSERT INTO subscriptions (id, user_id, tier, status, current_period_start, 
                                    current_period_end, cancel_at_period_end, price, 
                                    currency, payment_gateway_id, payment_method, 
                                    created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
            RETURNING *
            "#,
            Uuid::new_v4(),
            user_id,
            request.tier as SubscriptionTier,
            SubscriptionStatus::Pending as SubscriptionStatus,
            Utc::now(),
            Utc::now() + Duration::days(30),
            false,
            request.tier.cost(),
            "INR",
            order_response["id"].as_str().unwrap(),
            request.payment_method,
            Utc::now(),
            Utc::now()
        )
        .fetch_one(&mut *conn)
        .await?;
        
        Ok(subscription)
    }
    
    async fn create_razorpay_order(&self, request: &CreateSubscriptionRequest) -> Result<serde_json::Value, AppError> {
        let amount = request.tier.cost() * 100; // Convert to paise
        
        let order_data = json!({
            "amount": amount,
            "currency": "INR",
            "receipt": Uuid::new_v4().to_string(),
            "payment_capture": 1,
            "notes": {
                "tier": format!("{:?}", request.tier),
                "description": format!("{} subscription", request.tier)
            }
        });
        
        let response = self.client
            .post("https://api.razorpay.com/v1/orders")
            .basic_auth(&self.razorpay_key_id, Some(&self.razorpay_key_secret))
            .json(&order_data)
            .send()
            .await?;
        
        if !response.status().is_success() {
            return Err(AppError::BadRequest("Failed to create Razorpay order".to_string()));
        }
        
        let order_response: serde_json::Value = response.json().await?;
        Ok(order_response)
    }
    
    pub async fn verify_payment(&self, payment_id: &str, order_id: &str, signature: &str) -> Result<bool, AppError> {
        let payload = format!("{}{}", order_id, payment_id);
        let expected_signature = hmac_sha256::HMAC::mac(payload.as_bytes(), self.webhook_secret.as_bytes());
        
        let received_signature = hex::decode(signature)?;
        
        Ok(expected_signature == received_signature.as_slice())
    }
    
    pub async fn handle_webhook(&self, event_type: &str, payload: serde_json::Value) -> Result<(), AppError> {
        match event_type {
            "payment.captured" => {
                let payment_id = payload["payload"]["payment"]["entity"]["id"].as_str().unwrap();
                let order_id = payload["payload"]["payment"]["entity"]["order_id"].as_str().unwrap();
                
                // Update subscription status
                let mut conn = self.pool.get().await?;
                
                sqlx::query!(
                    r#"
                    UPDATE subscriptions 
                    SET status = $1, updated_at = $2
                    WHERE payment_gateway_id = $3
                    "#,
                    SubscriptionStatus::Active as SubscriptionStatus,
                    Utc::now(),
                    order_id
                )
                .execute(&mut *conn)
                .await?;
                
                // Create invoice
                sqlx::query!(
                    r#"
                    INSERT INTO subscription_invoices (id, subscription_id, amount, currency, 
                                                     status, payment_gateway_id, created_at)
                    SELECT $1, id, price, currency, 'paid', $2, $3
                    FROM subscriptions 
                    WHERE payment_gateway_id = $4
                    "#,
                    Uuid::new_v4(),
                    payment_id,
                    Utc::now(),
                    order_id
                )
                .execute(&mut *conn)
                .await?;
            }
            "payment.failed" => {
                let order_id = payload["payload"]["payment"]["entity"]["order_id"].as_str().unwrap();
                
                let mut conn = self.pool.get().await?;
                
                sqlx::query!(
                    r#"
                    UPDATE subscriptions 
                    SET status = $1, updated_at = $2
                    WHERE payment_gateway_id = $3
                    "#,
                    SubscriptionStatus::Inactive as SubscriptionStatus,
                    Utc::now(),
                    order_id
                )
                .execute(&mut *conn)
                .await?;
            }
            _ => {}
        }
        
        Ok(())
    }
    
    pub async fn cancel_subscription(&self, subscription_id: Uuid) -> Result<Subscription, AppError> {
        let mut conn = self.pool.get().await?;
        
        let subscription = sqlx::query_as!(
            Subscription,
            r#"
            UPDATE subscriptions 
            SET cancel_at_period_end = true, updated_at = $1
            WHERE id = $2
            RETURNING *
            "#,
            Utc::now(),
            subscription_id
        )
        .fetch_one(&mut *conn)
        .await?;
        
        // Cancel with Razorpay if needed
        if let Some(razorpay_id) = subscription.payment_gateway_id {
            self.cancel_razorpay_subscription(&razorpay_id).await?;
        }
        
        Ok(subscription)
    }
    
    async fn cancel_razorpay_subscription(&self, razorpay_id: &str) -> Result<(), AppError> {
        let response = self.client
            .post(&format!("https://api.razorpay.com/v1/subscriptions/{}/cancel", razorpay_id))
            .basic_auth(&self.razorpay_key_id, Some(&self.razorpay_key_secret))
            .send()
            .await?;
        
        if !response.status().is_success() {
            return Err(AppError::BadRequest("Failed to cancel Razorpay subscription".to_string()));
        }
        
        Ok(())
    }
}