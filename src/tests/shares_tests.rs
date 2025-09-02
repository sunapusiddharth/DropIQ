#[cfg(test)]
mod shares_tests {
    use super::*;
    use actix_web::{test, web, App};
    use terabox_storage::models::share::{CreateShareRequest, ShareType, SharePermissions};
    use terabox_storage::services::share_service::ShareService;
    use terabox_storage::utils::auth::AuthenticatedUser;

    #[actix_web::test]
    async fn test_create_share() {
        let share_service = web::Data::new(ShareService::new());
        let app = test::init_service(
            App::new()
                .app_data(share_service.clone())
                .service(web::scope("/api").configure(shares::init_routes))
        ).await;
        
        let create_request = CreateShareRequest {
            file_id: Uuid::new_v4(),
            share_type: ShareType::Link,
            permissions: SharePermissions::View,
            expires_at: None,
            password: None,
            max_downloads: None,
            recipients: None,
        };
        
        let req = test::TestRequest::post()
            .uri("/api/shares")
            .set_json(&create_request)
            .to_request();
        
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 201);
    }

    #[actix_web::test]
    async fn test_access_shared_file() {
        let share_service = web::Data::new(ShareService::new());
        let app = test::init_service(
            App::new()
                .app_data(share_service.clone())
                .service(web::scope("/api").configure(shares::init_routes))
        ).await;
        
        // First create a share
        let create_request = CreateShareRequest {
            file_id: Uuid::new_v4(),
            share_type: ShareType::Link,
            permissions: SharePermissions::View,
            expires_at: None,
            password: None,
            max_downloads: None,
            recipients: None,
        };
        
        let req = test::TestRequest::post()
            .uri("/api/shares")
            .set_json(&create_request)
            .to_request();
        
        let resp: ShareResponse = test::call_and_read_body_json(&app, req).await;
        
        // Now access the shared file
        let token = resp.share_url.split('/').last().unwrap();
        let req = test::TestRequest::get()
            .uri(&format!("/s/{}", token))
            .to_request();
        
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
    }

    #[actix_web::test]
    async fn test_protected_share() {
        let share_service = web::Data::new(ShareService::new());
        let app = test::init_service(
            App::new()
                .app_data(share_service.clone())
                .service(web::scope("/api").configure(shares::init_routes))
        ).await;
        
        // Create a password-protected share
        let create_request = CreateShareRequest {
            file_id: Uuid::new_v4(),
            share_type: ShareType::Link,
            permissions: SharePermissions::View,
            expires_at: None,
            password: Some("secret123".to_string()),
            max_downloads: None,
            recipients: None,
        };
        
        let req = test::TestRequest::post()
            .uri("/api/shares")
            .set_json(&create_request)
            .to_request();
        
        let resp: ShareResponse = test::call_and_read_body_json(&app, req).await;
        
        // Try to access without password
        let token = resp.share_url.split('/').last().unwrap();
        let req = test::TestRequest::get()
            .uri(&format!("/s/{}", token))
            .to_request();
        
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 400); // Should require password
        
        // Try to access with wrong password
        let req = test::TestRequest::get()
            .uri(&format!("/s/{}?password=wrong", token))
            .to_request();
        
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 400); // Wrong password
        
        // Try to access with correct password
        let req = test::TestRequest::get()
            .uri(&format!("/s/{}?password=secret123", token))
            .to_request();
        
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200); // Should work with correct password
    }

    #[actix_web::test]
    async fn test_social_sharing_urls() {
        use terabox_storage::utils::social_sharing::SocialSharing;
        
        let url = "https://example.com/s/abc123";
        let title = "Check out this file";
        
        let whatsapp_url = SocialSharing::generate_share_url(SocialPlatform::WhatsApp, url, title);
        assert!(whatsapp_url.contains("whatsapp.com"));
        assert!(whatsapp_url.contains("abc123"));
        
        let facebook_url = SocialSharing::generate_share_url(SocialPlatform::Facebook, url, title);
        assert!(facebook_url.contains("facebook.com"));
        assert!(facebook_url.contains("abc123"));
        
        let twitter_url = SocialSharing::generate_share_url(SocialPlatform::Twitter, url, title);
        assert!(twitter_url.contains("twitter.com"));
        assert!(twitter_url.contains("abc123"));
    }
}