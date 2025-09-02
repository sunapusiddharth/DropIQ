use actix_web::{web, HttpResponse, get, post};
use crate::error::AppError;
use crate::services::ai_service::{SearchQuery, AIService};
use crate::utils::auth::AuthenticatedUser;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct SearchRequest {
    pub query: String,
    pub filters: Option<SearchFilters>,
}

#[post("/api/ai/search")]
async fn search_files(
    data: web::Json<SearchRequest>,
    user: AuthenticatedUser,
    ai_service: web::Data<Box<dyn AIService>>,
) -> Result<HttpResponse, AppError> {
    let search_query = SearchQuery {
        text: data.query.clone(),
        filters: data.filters.clone(),
    };
    
    let results = ai_service.search_files(search_query).await
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    
    Ok(HttpResponse::Ok().json(results))
}

#[get("/api/ai/metadata/{file_id}")]
async fn get_file_metadata(
    file_id: web::Path<String>,
    user: AuthenticatedUser,
    ai_service: web::Data<Box<dyn AIService>>,
) -> Result<HttpResponse, AppError> {
    // In a real implementation, this would fetch from database
    // For now, we'll return a mock response
    let metadata = FileMetadata {
        file_id: file_id.into_inner(),
        categories: vec!["nature".to_string(), "outdoors".to_string()],
        tags: vec!["mountain".to_string(), "sky".to_string(), "clouds".to_string()],
        dominant_colors: vec!["#4A6572".to_string(), "#F0AA87".to_string()],
        objects_detected: vec!["mountain".to_string(), "sky".to_string()],
        text_extracted: Some("Beautiful mountain landscape with clouds".to_string()),
        people_count: Some(0),
        quality_score: 0.87,
        aesthetic_score: 0.92,
        created_at: chrono::Utc::now(),
    };
    
    Ok(HttpResponse::Ok().json(metadata))
}

#[post("/api/ai/recommendations")]
async fn get_recommendations(
    user: AuthenticatedUser,
    ai_service: web::Data<Box<dyn AIService>>,
) -> Result<HttpResponse, AppError> {
    // Get recommended files based on user's history and preferences
    // This would use collaborative filtering or content-based recommendation
    
    let recommendations = vec![
        SearchResult {
            file_id: "file1".to_string(),
            relevance_score: 0.95,
            metadata: FileMetadata {
                file_id: "file1".to_string(),
                categories: vec!["nature".to_string()],
                tags: vec!["forest".to_string(), "green".to_string()],
                dominant_colors: vec!["#4A6572".to_string()],
                objects_detected: vec!["tree".to_string()],
                text_extracted: Some("Green forest".to_string()),
                people_count: Some(0),
                quality_score: 0.82,
                aesthetic_score: 0.88,
                created_at: chrono::Utc::now(),
            },
        },
        SearchResult {
            file_id: "file2".to_string(),
            relevance_score: 0.87,
            metadata: FileMetadata {
                file_id: "file2".to_string(),
                categories: vec!["urban".to_string()],
                tags: vec!["city".to_string(), "building".to_string()],
                dominant_colors: vec!["#CCCCCC".to_string()],
                objects_detected: vec!["building".to_string(), "car".to_string()],
                text_extracted: Some("City skyline".to_string()),
                people_count: Some(3),
                quality_score: 0.79,
                aesthetic_score: 0.85,
                created_at: chrono::Utc::now(),
            },
        },
    ];
    
    Ok(HttpResponse::Ok().json(recommendations))
}

#[derive(Debug, Serialize)]
pub struct AICapabilities {
    image_analysis: bool,
    text_extraction: bool,
    object_detection: bool,
    categorization: bool,
    search: bool,
    recommendations: bool,
}

#[get("/api/ai/capabilities")]
async fn get_ai_capabilities() -> Result<HttpResponse, AppError> {
    let capabilities = AICapabilities {
        image_analysis: true,
        text_extraction: true,
        object_detection: true,
        categorization: true,
        search: true,
        recommendations: true,
    };
    
    Ok(HttpResponse::Ok().json(capabilities))
}

pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(search_files)
        .service(get_file_metadata)
        .service(get_recommendations)
        .service(get_ai_capabilities);
}