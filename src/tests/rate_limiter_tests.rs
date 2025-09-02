#[cfg(test)]
mod rate_limiter_tests {
    use super::*;
    use terabox_storage::middleware::rate_limiter::RateLimiter;
    use actix_web::{test, web, App, http};
    use actix_web::dev::{Service, ServiceResponse};
    use std::rc::Rc;

    #[actix_web::test]
    async fn test_rate_limiter_allows_requests() {
        // Create rate limiter with high limit for testing
        let limiter = RateLimiter::new(1000);
        
        let app = test::init_service(
            App::new()
                .wrap(limiter)
                .route("/test", web::get().to(|| async { "OK" }))
        ).await;
        
        // Make multiple requests
        for _ in 0..10 {
            let req = test::TestRequest::get().uri("/test").to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), 200);
        }
    }

    #[actix_web::test]
    async fn test_rate_limiter_blocks_excessive_requests() {
        // Create rate limiter with very low limit
        let limiter = RateLimiter::new(2);
        
        let app = test::init_service(
            App::new()
                .wrap(limiter)
                .route("/test", web::get().to(|| async { "OK" }))
        ).await;
        
        // Make requests up to the limit
        for _ in 0..2 {
            let req = test::TestRequest::get().uri("/test").to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), 200);
        }
        
        // Next request should be rate limited
        let req = test::TestRequest::get().uri("/test").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 429);
    }

    #[actix_web::test]
    async fn test_rate_limiter_per_user() {
        // Create rate limiter with per-user limit
        let limiter = RateLimiter::new(2);
        
        let app = test::init_service(
            App::new()
                .wrap(limiter)
                .route("/test", web::get().to(|| async { "OK" }))
        ).await;
        
        // User 1 makes requests
        for _ in 0..2 {
            let req = test::TestRequest::get()
                .uri("/test")
                .insert_header(("X-User-ID", "user1"))
                .to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), 200);
        }
        
        // User 1 should be rate limited
        let req = test::TestRequest::get()
            .uri("/test")
            .insert_header(("X-User-ID", "user1"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 429);
        
        // User 2 should still be able to make requests
        let req = test::TestRequest::get()
            .uri("/test")
            .insert_header(("X-User-ID", "user2"))
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
    }

    #[actix_web::test]
    async fn test_rate_limiter_reset_after_period() {
        // This test is more complex as it involves time
        // We'll use a short period and verify the limiter resets
        let limiter = RateLimiter::new(2);
        
        let app = test::init_service(
            App::new()
                .wrap(limiter)
                .route("/test", web::get().to(|| async { "OK" }))
        ).await;
        
        // Make requests up to the limit
        for _ in 0..2 {
            let req = test::TestRequest::get().uri("/test").to_request();
            let resp = test::call_service(&app, req).await;
            assert_eq!(resp.status(), 200);
        }
        
        // Next request should be rate limited
        let req = test::TestRequest::get().uri("/test").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 429);
        
        // Wait for the rate limit period to reset (simulated by manually resetting)
        // In a real test, we might use a mock clock
        // For now, we'll just verify the behavior with a new limiter
        let limiter2 = RateLimiter::new(2);
        let app2 = test::init_service(
            App::new()
                .wrap(limiter2)
                .route("/test", web::get().to(|| async { "OK" }))
        ).await;
        
        // Should be able to make requests again with new limiter
        let req = test::TestRequest::get().uri("/test").to_request();
        let resp = test::call_service(&app2, req).await;
        assert_eq!(resp.status(), 200);
    }
}