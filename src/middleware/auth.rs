use actix_web::{dev::Service, dev::ServiceRequest, dev::ServiceResponse, dev::Transform, Error, HttpMessage};
use futures_util::future::LocalBoxFuture;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation, Algorithm};
use serde::{Deserialize, Serialize};
use std::future::{ready, Ready};
use std::rc::Rc;
use crate::error::AppError;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // user ID
    pub email: String,
    pub auth0_id: String,
    pub exp: usize, // expiration time
    pub iat: usize, // issued at
}

#[derive(Debug, Clone)]
pub struct AuthenticatedUser {
    pub id: uuid::Uuid,
    pub email: String,
    pub auth0_id: String,
}

impl AuthenticatedUser {
    pub fn from_claims(claims: &Claims) -> Result<Self, AppError> {
        let user_id = uuid::Uuid::parse_str(&claims.sub)
            .map_err(|_| AppError::Unauthorized)?;
            
        Ok(Self {
            id: user_id,
            email: claims.email.clone(),
            auth0_id: claims.auth0_id.clone(),
        })
    }
}

pub struct AuthMiddleware {
    jwt_secret: String,
}

impl AuthMiddleware {
    pub fn new(jwt_secret: String) -> Self {
        Self { jwt_secret }
    }
    
    pub fn create_token(&self, user_id: uuid::Uuid, email: &str, auth0_id: &str, expires_in: i64) -> Result<String, AppError> {
        let now = chrono::Utc::now();
        let exp = (now + chrono::Duration::seconds(expires_in)).timestamp() as usize;
        let iat = now.timestamp() as usize;
        
        let claims = Claims {
            sub: user_id.to_string(),
            email: email.to_string(),
            auth0_id: auth0_id.to_string(),
            exp,
            iat,
        };
        
        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_ref()),
        ).map_err(|e| AppError::Internal)?;
        
        Ok(token)
    }
    
    pub fn validate_token(&self, token: &str) -> Result<Claims, AppError> {
        let decoding_key = DecodingKey::from_secret(self.jwt_secret.as_ref());
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = true;
        
        let token_data = decode::<Claims>(token, &decoding_key, &validation)
            .map_err(|e| match e.kind() {
                jsonwebtoken::errors::ErrorKind::ExpiredSignature => AppError::Unauthorized,
                _ => AppError::Unauthorized,
            })?;
        
        Ok(token_data.claims)
    }
}

impl<S, B> Transform<S, ServiceRequest> for AuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = AuthMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(AuthMiddlewareService {
            service: Rc::new(service),
            jwt_secret: self.jwt_secret.clone(),
        }))
    }
}

pub struct AuthMiddlewareService<S> {
    service: Rc<S>,
    jwt_secret: String,
}

impl<S, B> Service<ServiceRequest> for AuthMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(&self, ctx: &mut std::task::Context<'_>) -> std::task::Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = self.service.clone();
        let jwt_secret = self.jwt_secret.clone();
        
        // Skip authentication for certain paths
        let path = req.path();
        if path.starts_with("/api/auth/") || 
           path.starts_with("/s/") || // public shares
           path.starts_with("/health") ||
           path == "/" {
            return Box::pin(service.call(req));
        }
        
        Box::pin(async move {
            // Extract token from Authorization header
            let auth_header = req.headers()
                .get("Authorization")
                .and_then(|h| h.to_str().ok())
                .ok_or_else(|| AppError::Unauthorized)?;
                
            if !auth_header.starts_with("Bearer ") {
                return Err(AppError::Unauthorized.into());
            }
            
            let token = &auth_header[7..]; // Remove "Bearer " prefix
            
            // Validate token
            let auth_middleware = AuthMiddleware::new(jwt_secret);
            let claims = auth_middleware.validate_token(token)
                .map_err(|e| Error::from(e))?;
            
            // Create authenticated user
            let authenticated_user = AuthenticatedUser::from_claims(&claims)
                .map_err(|e| Error::from(e))?;
            
            // Insert user into request extensions
            req.extensions_mut().insert(authenticated_user);
            
            // Continue with the request
            service.call(req).await
        })
    }
}

// Utility functions for Auth0 integration
pub async fn exchange_auth0_code(code: &str, config: &AuthConfig) -> Result<Auth0TokenResponse, AppError> {
    let client = reqwest::Client::new();
    
    let params = [
        ("grant_type", "authorization_code"),
        ("client_id", &config.auth0_client_id),
        ("client_secret", &config.auth0_client_secret),
        ("code", code),
        ("redirect_uri", "http://localhost:3000/callback"), // Should be configurable
    ];
    
    let token_url = format!("https://{}/oauth/token", config.auth0_domain);
    
    let response = client
        .post(&token_url)
        .form(&params)
        .send()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
        
    if !response.status().is_success() {
        return Err(AppError::BadRequest("Auth0 token exchange failed".to_string()));
    }
    
    let token_response: Auth0TokenResponse = response.json()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
        
    Ok(token_response)
}

pub async fn get_auth0_user_info(access_token: &str, config: &AuthConfig) -> Result<Auth0UserInfo, AppError> {
    let client = reqwest::Client::new();
    
    let user_info_url = format!("https://{}/userinfo", config.auth0_domain);
    
    let response = client
        .get(&user_info_url)
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
        
    if !response.status().is_success() {
        return Err(AppError::BadRequest("Failed to get user info from Auth0".to_string()));
    }
    
    let user_info: Auth0UserInfo = response.json()
        .await
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
        
    Ok(user_info)
}

// API key authentication utility
pub async fn validate_api_key(api_key: &str, pool: &sqlx::PgPool) -> Result<AuthenticatedUser, AppError> {
    let mut conn = pool.acquire().await?;
    
    let result = sqlx::query!(
        r#"
        SELECT u.id, u.email, u.auth0_id, ak.expires_at
        FROM api_keys ak
        JOIN users u ON ak.user_id = u.id
        WHERE ak.key = $1 AND u.is_active = true
        "#,
        api_key
    )
    .fetch_optional(&mut conn)
    .await?;
    
    let record = result.ok_or_else(|| AppError::Unauthorized)?;
    
    // Check if API key is expired
    if let Some(expires_at) = record.expires_at {
        if chrono::Utc::now() > expires_at {
            return Err(AppError::Unauthorized);
        }
    }
    
    // Update last used timestamp
    sqlx::query!(
        "UPDATE api_keys SET last_used = $1 WHERE key = $2",
        chrono::Utc::now(),
        api_key
    )
    .execute(&mut conn)
    .await?;
    
    Ok(AuthenticatedUser {
        id: record.id,
        email: record.email,
        auth0_id: record.auth0_id,
    })
}