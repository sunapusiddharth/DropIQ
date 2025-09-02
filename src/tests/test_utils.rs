use terabox_storage::utils::crypto::{encrypt_data, decrypt_data};
use terabox_storage::models::user::{User, SubscriptionTier};
use terabox_storage::error::AppError;
use bytes::Bytes;

pub fn create_test_user() -> User {
    User {
        id: "test-user-123".to_string(),
        email: "test@example.com".to_string(),
        auth0_id: "auth0|test123".to_string(),
        storage_used: 0,
        storage_limit: SubscriptionTier::Free.storage_limit(),
        tier: SubscriptionTier::Free,
        ip_address: Some("127.0.0.1".to_string()),
        last_login: chrono::Utc::now(),
    }
}

pub fn create_test_data() -> Bytes {
    Bytes::from("This is test data for encryption and storage operations")
}

pub fn test_encryption_roundtrip() {
    let key = b"very-secret-key-that-is-32-bytes!"; // 32 bytes for ChaCha20Poly1305
    let test_data = create_test_data();
    
    // Encrypt
    let encrypted = encrypt_data(&test_data, key).unwrap();
    
    // Decrypt
    let decrypted = decrypt_data(&encrypted, key).unwrap();
    
    // Verify
    assert_eq!(test_data, decrypted);
}

pub fn assert_app_error(error: AppError, expected_type: AppError) {
    match (error, expected_type) {
        (AppError::Unauthorized, AppError::Unauthorized) => (),
        (AppError::Forbidden, AppError::Forbidden) => (),
        (AppError::PayloadTooLarge, AppError::PayloadTooLarge) => (),
        (AppError::StorageLimitExceeded, AppError::StorageLimitExceeded) => (),
        (AppError::RateLimitExceeded(_), AppError::RateLimitExceeded(_)) => (),
        (AppError::Internal, AppError::Internal) => (),
        (AppError::BadRequest(_), AppError::BadRequest(_)) => (),
        _ => panic!("Error types don't match"),
    }
}