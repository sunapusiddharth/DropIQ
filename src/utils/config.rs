use serde::Deserialize;
use std::env;
use std::net::{IpAddr, Ipv4Addr};
use dotenv::dotenv;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    // Server configuration
    pub host: String,
    pub port: u16,
    
    // Database configuration
    pub database_url: String,
    pub max_connections: u32,
    
    // Storage configuration
    pub storage_backend: String,
    pub local_storage_path: String,
    pub terabox_api_key: Option<String>,
    pub terabox_base_url: Option<String>,
    
    // Authentication configuration
    pub jwt_secret: String,
    pub jwt_expires_in: i64,
    pub auth0_domain: String,
    pub auth0_client_id: String,
    pub auth0_client_secret: String,
    pub auth0_audience: String,
    
    // Payment configuration
    pub razorpay_key_id: String,
    pub razorpay_key_secret: String,
    pub razorpay_webhook_secret: String,
    
    // AI configuration
    pub use_openai: bool,
    pub openai_api_key: Option<String>,
    
    // Rate limiting
    pub rate_limit_per_minute: u32,
    
    // CORS
    pub allowed_origin: String,
    
    // Security
    pub enable_rate_limiting: bool,
    pub enable_cors: bool,
}

impl Config {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        dotenv().ok(); // Load .env file if it exists
        
        let database_url = env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set");
            
        let jwt_secret = env::var("JWT_SECRET")
            .expect("JWT_SECRET must be set");
            
        if jwt_secret.len() < 32 {
            panic!("JWT_SECRET must be at least 32 characters long for security");
        }
        
        Ok(Config {
            // Server
            host: env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: env::var("PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .expect("PORT must be a number"),
            
            // Database
            database_url,
            max_connections: env::var("MAX_CONNECTIONS")
                .unwrap_or_else(|_| "5".to_string())
                .parse()
                .expect("MAX_CONNECTIONS must be a number"),
            
            // Storage
            storage_backend: env::var("STORAGE_BACKEND").unwrap_or_else(|_| "local".to_string()),
            local_storage_path: env::var("LOCAL_STORAGE_PATH").unwrap_or_else(|_| "./storage".to_string()),
            terabox_api_key: env::var("TERABOX_API_KEY").ok(),
            terabox_base_url: env::var("TERABOX_BASE_URL").ok(),
            
            // Authentication
            jwt_secret,
            jwt_expires_in: env::var("JWT_EXPIRES_IN")
                .unwrap_or_else(|_| "3600".to_string()) // 1 hour
                .parse()
                .expect("JWT_EXPIRES_IN must be a number"),
            auth0_domain: env::var("AUTH0_DOMAIN").expect("AUTH0_DOMAIN must be set"),
            auth0_client_id: env::var("AUTH0_CLIENT_ID").expect("AUTH0_CLIENT_ID must be set"),
            auth0_client_secret: env::var("AUTH0_CLIENT_SECRET").expect("AUTH0_CLIENT_SECRET must be set"),
            auth0_audience: env::var("AUTH0_AUDIENCE").expect("AUTH0_AUDIENCE must be set"),
            
            // Payment
            razorpay_key_id: env::var("RAZORPAY_KEY_ID").expect("RAZORPAY_KEY_ID must be set"),
            razorpay_key_secret: env::var("RAZORPAY_KEY_SECRET").expect("RAZORPAY_KEY_SECRET must be set"),
            razorpay_webhook_secret: env::var("RAZORPAY_WEBHOOK_SECRET").expect("RAZORPAY_WEBHOOK_SECRET must be set"),
            
            // AI
            use_openai: env::var("USE_OPENAI")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .expect("USE_OPENAI must be true or false"),
            openai_api_key: env::var("OPENAI_API_KEY").ok(),
            
            // Rate limiting
            rate_limit_per_minute: env::var("RATE_LIMIT_PER_MINUTE")
                .unwrap_or_else(|_| "60".to_string())
                .parse()
                .expect("RATE_LIMIT_PER_MINUTE must be a number"),
            
            // CORS
            allowed_origin: env::var("ALLOWED_ORIGIN").unwrap_or_else(|_| "*".to_string()),
            
            // Security flags
            enable_rate_limiting: env::var("ENABLE_RATE_LIMITING")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .expect("ENABLE_RATE_LIMITING must be true or false"),
            enable_cors: env::var("ENABLE_CORS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .expect("ENABLE_CORS must be true or false"),
        })
    }
    
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        
        // Validate JWT secret length
        if self.jwt_secret.len() < 32 {
            errors.push("JWT_SECRET must be at least 32 characters long".to_string());
        }
        
        // Validate storage backend
        if self.storage_backend != "local" && self.storage_backend != "terabox" {
            errors.push("STORAGE_BACKEND must be either 'local' or 'terabox'".to_string());
        }
        
        // Validate terabox configuration if using terabox
        if self.storage_backend == "terabox" {
            if self.terabox_api_key.is_none() {
                errors.push("TERABOX_API_KEY must be set when using terabox storage".to_string());
            }
            if self.terabox_base_url.is_none() {
                errors.push("TERABOX_BASE_URL must be set when using terabox storage".to_string());
            }
        }
        
        // Validate OpenAI configuration if using OpenAI
        if self.use_openai && self.openai_api_key.is_none() {
            errors.push("OPENAI_API_KEY must be set when USE_OPENAI is true".to_string());
        }
        
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

// Default implementation for testing
impl Default for Config {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 8080,
            database_url: "postgres://user:password@localhost:5432/terabox".to_string(),
            max_connections: 5,
            storage_backend: "local".to_string(),
            local_storage_path: "./storage".to_string(),
            terabox_api_key: None,
            terabox_base_url: None,
            jwt_secret: "super-secret-jwt-key-at-least-32-chars-long".to_string(),
            jwt_expires_in: 3600,
            auth0_domain: "your-domain.auth0.com".to_string(),
            auth0_client_id: "your-client-id".to_string(),
            auth0_client_secret: "your-client-secret".to_string(),
            auth0_audience: "your-audience".to_string(),
            razorpay_key_id: "razorpay-key-id".to_string(),
            razorpay_key_secret: "razorpay-key-secret".to_string(),
            razorpay_webhook_secret: "razorpay-webhook-secret".to_string(),
            use_openai: false,
            openai_api_key: None,
            rate_limit_per_minute: 60,
            allowed_origin: "*".to_string(),
            enable_rate_limiting: true,
            enable_cors: true,
        }
    }
}