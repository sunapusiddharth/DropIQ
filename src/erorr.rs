use actix_web::{HttpResponse, ResponseError};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Authentication required")]
    Unauthorized,
    #[error("User doesn't have access to this resource")]
    Forbidden,
    #[error("Request entity too large")]
    PayloadTooLarge,
    #[error("Storage limit exceeded")]
    StorageLimitExceeded,
    #[error("Rate limit exceeded: {0}")]
    RateLimitExceeded(String),
    #[error("Internal server error")]
    Internal,
    #[error("Bad request: {0}")]
    BadRequest(String),
}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        match self {
            AppError::Unauthorized => HttpResponse::Unauthorized().json("Authentication required"),
            AppError::Forbidden => HttpResponse::Forbidden().json("Access denied"),
            AppError::PayloadTooLarge => HttpResponse::PayloadTooLarge().json("File too large"),
            AppError::StorageLimitExceeded => {
                HttpResponse::BadRequest().json("Storage limit exceeded")
            }
            AppError::RateLimitExceeded(msg) => HttpResponse::TooManyRequests().json(msg),
            AppError::Internal => HttpResponse::InternalServerError().json("Internal server error"),
            AppError::BadRequest(msg) => HttpResponse::BadRequest().json(msg),
        }
    }
}
