use actix_web::{web, HttpResponse, get, post, delete};
use crate::error::AppError;
use crate::models::share::{CreateShareRequest, ShareType, SharePermissions};
use crate::services::share_service::ShareService;
use crate::utils::auth::AuthenticatedUser;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct ShareAccessRequest {
    pub password: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShareResponse {
    pub share_url: String,
    pub share_id: String,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[post("/api/shares")]
async fn create_share(
    data: web::Json<CreateShareRequest>,
    user: AuthenticatedUser,
    share_service: web::Data<ShareService>,
) -> Result<HttpResponse, AppError> {
    let share = share_service.create_share(data.into_inner(), user.id).await?;
    
    // Generate share URL
    let share_url = format!("https://example.com/s/{}", share.token);
    
    let response = ShareResponse {
        share_url,
        share_id: share.id.to_string(),
        expires_at: share.expires_at,
    };
    
    Ok(HttpResponse::Created().json(response))
}

#[get("/api/shares/{share_id}")]
async fn get_share(
    share_id: web::Path<String>,
    user: AuthenticatedUser,
    share_service: web::Data<ShareService>,
) -> Result<HttpResponse, AppError> {
    let share_id = Uuid::parse_str(&share_id).map_err(|_| AppError::BadRequest("Invalid share ID".to_string()))?;
    
    // Get share details (pseudo-code)
    // let share = share_service.get_share_by_id(share_id, user.id).await?;
    
    Ok(HttpResponse::Ok().json(share))
}

#[get("/api/shares")]
async fn list_shares(
    user: AuthenticatedUser,
    share_service: web::Data<ShareService>,
) -> Result<HttpResponse, AppError> {
    // Get user's shares (pseudo-code)
    // let shares = share_service.get_user_shares(user.id).await?;
    let shares = vec![];
    
    Ok(HttpResponse::Ok().json(shares))
}

#[delete("/api/shares/{share_id}")]
async fn delete_share(
    share_id: web::Path<String>,
    user: AuthenticatedUser,
    share_service: web::Data<ShareService>,
) -> Result<HttpResponse, AppError> {
    let share_id = Uuid::parse_str(&share_id).map_err(|_| AppError::BadRequest("Invalid share ID".to_string()))?;
    
    // Delete share (pseudo-code)
    // share_service.delete_share(share_id, user.id).await?;
    
    Ok(HttpResponse::NoContent().finish())
}

#[get("/s/{token}")]
async fn access_shared_file(
    token: web::Path<String>,
    access_request: web::Query<ShareAccessRequest>,
    share_service: web::Data<ShareService>,
    req: actix_web::HttpRequest,
) -> Result<HttpResponse, AppError> {
    let user_agent = req.headers().get("User-Agent").map(|h| h.to_str().unwrap().to_string());
    let ip_address = req.connection_info().realip_remote_addr().map(|s| s.to_string());
    
    // Get share
    let share = share_service.get_share(&token, access_request.password.clone()).await?;
    
    // Record access activity
    share_service.record_share_activity(
        share.id, 
        "view".to_string(), 
        user_agent, 
        ip_address,
        None
    ).await?;
    
    // Redirect to file or show file content based on permissions
    match share.permissions {
        SharePermissions::View => {
            // Return file content
            Ok(HttpResponse::Ok().body("File content would be here"))
        }
        SharePermissions::Download => {
            // Trigger file download
            Ok(HttpResponse::Ok()
                .content_type("application/octet-stream")
                .header("Content-Disposition", "attachment")
                .body("File content would be here"))
        }
        SharePermissions::Edit => {
            // Return edit interface
            Ok(HttpResponse::Ok().body("Edit interface would be here"))
        }
    }
}

#[get("/api/shares/stats")]
async fn get_share_stats(
    user: AuthenticatedUser,
    share_service: web::Data<ShareService>,
) -> Result<HttpResponse, AppError> {
    let stats = share_service.get_share_stats(user.id).await?;
    Ok(HttpResponse::Ok().json(stats))
}

pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(create_share)
        .service(get_share)
        .service(list_shares)
        .service(delete_share)
        .service(access_shared_file)
        .service(get_share_stats);
}