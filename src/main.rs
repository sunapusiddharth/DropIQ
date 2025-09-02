use actix_cors::Cors;
use actix_web::{web, App, HttpServer};
use utils::config::Config;
use actix_web::{web, App, HttpServer};
use terabox_storage::{
    services::{
        user_service::UserService,
        file_service::FileService,
        payment_service::PaymentService,
        share_service::ShareService,
        ai_service::{MultiModalAIService, AIService},
        ai_queue::AIProcessingQueue
    },
    storage::{terabox::TeraboxStorage, StorageBackend},
    utils::config::Config,
};

mod error;
mod middleware;
mod models;
mod routes;
mod services;
mod storage;
mod utils;




#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();
let config = Config::from_env().expect("Failed to load configuration");
    // Initialize logging
    tracing_subscriber::fmt::init();
    
    // Load configuration
    let config = Config::from_env().expect("Failed to load configuration");
    let auth_middleware = middleware::auth::AuthMiddleware::new(config.jwt_secret.clone());

    // Initialize database pool
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await
        .expect("Failed to connect to database");
    
    // Initialize storage backend
    let storage: Box<dyn StorageBackend> = match config.storage_backend.as_str() {
        "terabox" => Box::new(TeraboxStorage::new(
            config.terabox_api_key.clone(),
            config.terabox_base_url.clone(),
        )),
        "local" => Box::new(storage::local::LocalStorage::new(
            config.local_storage_path.clone(),
        )),
        _ => panic!("Unknown storage backend"),
    };
    
    // Initialize rate limiter
    let rate_limiter = middleware::rate_limiter::RateLimiter::new(config.rate_limit_per_minute);
    
    // Initialize all services
    let user_service = UserService::new(pool.clone());
    let file_service = FileService::new(
        std::sync::Arc::new(user_service.clone()),
        std::sync::Arc::new(storage.clone()),
    );
    let payment_service = PaymentService::new(
        config.razorpay_key_id.clone(),
        config.razorpay_key_secret.clone(),
        config.razorpay_webhook_secret.clone(),
    );
    let share_service = ShareService::new();
    let ai_service: Box<dyn AIService> = Box::new(MultiModalAIService::new(
        config.use_openai,
        config.openai_api_key.clone(),
    ));
    
    // Start HTTP server
    HttpServer::new(move || {
        let cors = actix_cors::Cors::default()
            .allowed_origin(&config.allowed_origin)
            .allowed_methods(vec!["GET", "POST", "PUT", "DELETE"])
            .allowed_headers(vec!["Authorization", "Content-Type"])
            .max_age(3600);
        
        App::new()
        .wrap(auth_middleware)
            // Database and configuration
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(config.clone()))
            
            // Storage backend
            .app_data(web::Data::new(storage.clone()))
            
            // All services that routes depend on
            .app_data(web::Data::new(user_service.clone()))
            .app_data(web::Data::new(file_service.clone()))
            .app_data(web::Data::new(payment_service.clone()))
            .app_data(web::Data::new(share_service.clone()))
            .app_data(web::Data::new(ai_service.clone()))
            
            // Middleware
            .wrap(cors)
            .wrap(tracing_actix_web::TracingLogger::default())
            .wrap(rate_limiter.clone())
            .wrap(middleware::auth::AuthMiddleware)
            
            // Routes configuration
            .configure(routes::init_routes)
    })
    .bind((config.host.as_str(), config.port))?
    .run()
    .await
}