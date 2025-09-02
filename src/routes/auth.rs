use actix_web::{web, HttpResponse, get, post};
use crate::error::AppError;
use crate::services::user_service::UserService;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Auth0Callback {
    pub code: String,
    pub state: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user_id: String,
    pub email: String,
}

#[post("/api/auth/callback")]
async fn auth_callback(
    data: web::Json<Auth0Callback>,
    user_service: web::Data<UserService>,
) -> Result<HttpResponse, AppError> {
    // Exchange code for token with Auth0
    let token_response = exchange_code_for_token(&data.code).await?;
    
    // Get user info from Auth0
    let user_info = get_user_info(&token_response.access_token).await?;
    
    // Find or create user
    let user = user_service.get_user_by_auth0_id(&user_info.sub).await
        .or_else(|_| user_service.create_user(CreateUserRequest {
            email: user_info.email,
            auth0_id: user_info.sub,
        }))?;
    
    // Record login
    user_service.record_login_attempt(user.id, "127.0.0.1", "test", true).await?;
    
    let response = AuthResponse {
        token: token_response.access_token,
        user_id: user.id.to_string(),
        email: user.email,
    };
    
    Ok(HttpResponse::Ok().json(response))
}

#[get("/api/auth/profile")]
async fn get_profile(
    user: AuthenticatedUser,
    user_service: web::Data<UserService>,
) -> Result<HttpResponse, AppError> {
    let user = user_service.get_user(user.id).await?;
    Ok(HttpResponse::Ok().json(user))
}

async fn exchange_code_for_token(code: &str) -> Result<Auth0TokenResponse, AppError> {
    // Implementation to exchange code for token with Auth0
    Ok(Auth0TokenResponse {
        access_token: "token".to_string(),
        token_type: "Bearer".to_string(),
        expires_in: 3600,
    })
}

async fn get_user_info(access_token: &str) -> Result<Auth0UserInfo, AppError> {
    // Implementation to get user info from Auth0
    Ok(Auth0UserInfo {
        sub: "auth0|123".to_string(),
        email: "test@example.com".to_string(),
    })
}

#[derive(Debug, Deserialize)]
struct Auth0TokenResponse {
    access_token: String,
    token_type: String,
    expires_in: u64,
}

#[derive(Debug, Deserialize)]
struct Auth0UserInfo {
    sub: String,
    email: String,
}

pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(auth_callback)
        .service(get_profile);
}