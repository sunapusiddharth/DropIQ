use crate::error::AppError;
use crate::models::user::{User, UserStats, CreateUserRequest, UpdateUserRequest, LoginHistory};
use crate::storage::postgres::PgPool;
use uuid::Uuid;
use chrono::Utc;

pub struct UserService {
    pool: PgPool,
}

impl UserService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    
    pub async fn create_user(&self, request: CreateUserRequest) -> Result<User, AppError> {
        let mut conn = self.pool.get().await?;
        
        let user = sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (id, email, auth0_id, storage_used, storage_limit, tier, 
                             ip_address, last_login, is_active, two_factor_enabled, 
                             login_attempts, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
            RETURNING *
            "#,
            Uuid::new_v4(),
            request.email,
            request.auth0_id,
            0,
            SubscriptionTier::Free.storage_limit(),
            SubscriptionTier::Free as SubscriptionTier,
            None::<String>,
            Utc::now(),
            true,
            false,
            0,
            Utc::now(),
            Utc::now()
        )
        .fetch_one(&mut *conn)
        .await?;
        
        Ok(user)
    }
    
    pub async fn get_user(&self, user_id: Uuid) -> Result<User, AppError> {
        let mut conn = self.pool.get().await?;
        
        let user = sqlx::query_as!(
            User,
            "SELECT * FROM users WHERE id = $1 AND is_active = true",
            user_id
        )
        .fetch_one(&mut *conn)
        .await?;
        
        Ok(user)
    }
    
    pub async fn get_user_by_auth0_id(&self, auth0_id: &str) -> Result<User, AppError> {
        let mut conn = self.pool.get().await?;
        
        let user = sqlx::query_as!(
            User,
            "SELECT * FROM users WHERE auth0_id = $1 AND is_active = true",
            auth0_id
        )
        .fetch_one(&mut *conn)
        .await?;
        
        Ok(user)
    }
    
    pub async fn update_user(&self, user_id: Uuid, request: UpdateUserRequest) -> Result<User, AppError> {
        let mut conn = self.pool.get().await?;
        
        let user = sqlx::query_as!(
            User,
            r#"
            UPDATE users 
            SET tier = COALESCE($1, tier),
                is_active = COALESCE($2, is_active),
                two_factor_enabled = COALESCE($3, two_factor_enabled),
                updated_at = $4
            WHERE id = $5
            RETURNING *
            "#,
            request.tier.map(|t| t as SubscriptionTier),
            request.is_active,
            request.two_factor_enabled,
            Utc::now(),
            user_id
        )
        .fetch_one(&mut *conn)
        .await?;
        
        Ok(user)
    }
    
    pub async fn update_storage_usage(&self, user_id: Uuid, size_delta: i64) -> Result<User, AppError> {
        let mut conn = self.pool.get().await?;
        
        let user = sqlx::query_as!(
            User,
            r#"
            UPDATE users 
            SET storage_used = storage_used + $1,
                updated_at = $2
            WHERE id = $3 AND storage_used + $1 <= storage_limit
            RETURNING *
            "#,
            size_delta,
            Utc::now(),
            user_id
        )
        .fetch_one(&mut *conn)
        .await?;
        
        Ok(user)
    }
    
    pub async fn record_login_attempt(&self, user_id: Uuid, ip_address: &str, 
                                    user_agent: &str, success: bool) -> Result<(), AppError> {
        let mut conn = self.pool.get().await?;
        
        sqlx::query!(
            r#"
            INSERT INTO login_history (id, user_id, ip_address, user_agent, success, created_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
            Uuid::new_v4(),
            user_id,
            ip_address,
            user_agent,
            success,
            Utc::now()
        )
        .execute(&mut *conn)
        .await?;
        
        if !success {
            sqlx::query!(
                r#"
                UPDATE users 
                SET login_attempts = login_attempts + 1,
                    last_login_attempt = $1
                WHERE id = $2
                "#,
                Utc::now(),
                user_id
            )
            .execute(&mut *conn)
            .await?;
        } else {
            sqlx::query!(
                r#"
                UPDATE users 
                SET login_attempts = 0,
                    last_login = $1,
                    last_login_attempt = $2
                WHERE id = $3
                "#,
                Utc::now(),
                Utc::now(),
                user_id
            )
            .execute(&mut *conn)
            .await?;
        }
        
        Ok(())
    }
    
    pub async fn get_user_stats(&self) -> Result<UserStats, AppError> {
        let mut conn = self.pool.get().await?;
        
        let stats = sqlx::query_as!(
            UserStats,
            r#"
            SELECT 
                COUNT(*) as total_users,
                COUNT(*) FILTER (WHERE is_active = true) as active_users,
                COALESCE(SUM(storage_used), 0) as storage_used,
                COALESCE(SUM(storage_limit), 0) as storage_capacity,
                COALESCE(AVG(file_count), 0) as average_files_per_user
            FROM users
            LEFT JOIN (
                SELECT user_id, COUNT(*) as file_count 
                FROM files 
                WHERE deleted_at IS NULL 
                GROUP BY user_id
            ) f ON users.id = f.user_id
            "#
        )
        .fetch_one(&mut *conn)
        .await?;
        
        Ok(stats)
    }
}