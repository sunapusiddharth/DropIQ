#[cfg(test)]
mod ai_tests {
    use super::*;
    use actix_web::{test, web, App};
    use terabox_storage::services::ai_service::{MultiModalAIService, SearchQuery};
    use terabox_storage::utils::auth::AuthenticatedUser;

    #[actix_web::test]
    async fn test_search_files() {
        let ai_service = web::Data::new(Box::new(MultiModalAIService::new(false, None)) as Box<dyn AIService>);
        let app = test::init_service(
            App::new()
                .app_data(ai_service.clone())
                .service(web::scope("/api/ai").configure(ai_routes::init_routes))
        ).await;
        
        let search_request = SearchRequest {
            query: "mountain landscape".to_string(),
            filters: None,
        };
        
        let req = test::TestRequest::post()
            .uri("/api/ai/search")
            .set_json(&search_request)
            .to_request();
        
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
        
        // Verify response contains expected structure
        let results: Vec<SearchResult> = test::read_body_json(resp).await;
        assert!(!results.is_empty());
    }

    #[actix_web::test]
    async fn test_get_file_metadata() {
        let ai_service = web::Data::new(Box::new(MultiModalAIService::new(false, None)) as Box<dyn AIService>);
        let app = test::init_service(
            App::new()
                .app_data(ai_service.clone())
                .service(web::scope("/api/ai").configure(ai_routes::init_routes))
        ).await;
        
        let req = test::TestRequest::get()
            .uri("/api/ai/metadata/test-file-123")
            .to_request();
        
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), 200);
        
        let metadata: FileMetadata = test::read_body_json(resp).await;
        assert_eq!(metadata.file_id, "test-file-123");
        assert!(!metadata.tags.is_empty());
    }

    #[test]
    fn test_image_classification() {
        let ai_service = MultiModalAIService::new(false, None);
        let test_image = image::open("test_data/test_image.jpg").unwrap();
        
        let categories = tokio::runtime::Runtime::new().unwrap()
            .block_on(ai_service.classify_image(&test_image));
        
        assert!(categories.is_ok());
        let categories = categories.unwrap();
        assert!(!categories.is_empty());
    }

    #[test]
    fn test_search_indexing() {
        let ai_service = MultiModalAIService::new(false, None);
        let query = SearchQuery {
            text: "nature".to_string(),
            filters: None,
        };
        
        let results = tokio::runtime::Runtime::new().unwrap()
            .block_on(ai_service.search_files(query));
        
        assert!(results.is_ok());
        let results = results.unwrap();
        // Should return some results for the test index
        assert!(!results.is_empty());
    }
}