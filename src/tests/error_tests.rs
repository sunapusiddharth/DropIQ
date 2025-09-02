#[cfg(test)]
mod error_tests {
    use super::*;
    use terabox_storage::error::AppError;
    use actix_web::{HttpResponse, test::TestRequest};
    use test_utils::assert_app_error;

    #[test]
    fn test_error_responses() {
        // Test Unauthorized
        let error = AppError::Unauthorized;
        let response = error.error_response();
        assert_eq!(response.status(), 401);
        
        // Test Forbidden
        let error = AppError::Forbidden;
        let response = error.error_response();
        assert_eq!(response.status(), 403);
        
        // Test PayloadTooLarge
        let error = AppError::PayloadTooLarge;
        let response = error.error_response();
        assert_eq!(response.status(), 413);
        
        // Test StorageLimitExceeded
        let error = AppError::StorageLimitExceeded;
        let response = error.error_response();
        assert_eq!(response.status(), 400);
        
        // Test RateLimitExceeded
        let error = AppError::RateLimitExceeded("Test message".to_string());
        let response = error.error_response();
        assert_eq!(response.status(), 429);
        
        // Test Internal
        let error = AppError::Internal;
        let response = error.error_response();
        assert_eq!(response.status(), 500);
        
        // Test BadRequest
        let error = AppError::BadRequest("Test message".to_string());
        let response = error.error_response();
        assert_eq!(response.status(), 400);
    }

    #[test]
    fn test_error_matching() {
        assert_app_error(AppError::Unauthorized, AppError::Unauthorized);
        assert_app_error(AppError::Forbidden, AppError::Forbidden);
        assert_app_error(AppError::PayloadTooLarge, AppError::PayloadTooLarge);
        assert_app_error(AppError::StorageLimitExceeded, AppError::StorageLimitExceeded);
        assert_app_error(
            AppError::RateLimitExceeded("Test".to_string()), 
            AppError::RateLimitExceeded("Different".to_string())
        );
        assert_app_error(AppError::Internal, AppError::Internal);
        assert_app_error(
            AppError::BadRequest("Test".to_string()), 
            AppError::BadRequest("Different".to_string())
        );
    }

    #[test]
    fn test_error_display() {
        assert_eq!(AppError::Unauthorized.to_string(), "Authentication required");
        assert_eq!(AppError::Forbidden.to_string(), "User doesn't have access to this resource");
        assert_eq!(AppError::PayloadTooLarge.to_string(), "Request entity too large");
        assert_eq!(AppError::StorageLimitExceeded.to_string(), "Storage limit exceeded");
        assert_eq!(
            AppError::RateLimitExceeded("Test message".to_string()).to_string(), 
            "Rate limit exceeded: Test message"
        );
        assert_eq!(AppError::Internal.to_string(), "Internal server error");
        assert_eq!(
            AppError::BadRequest("Test message".to_string()).to_string(), 
            "Bad request: Test message"
        );
    }
}