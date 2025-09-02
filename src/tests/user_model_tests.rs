#[cfg(test)]
mod user_model_tests {
    use super::*;
    use terabox_storage::models::user::{User, SubscriptionTier};
    use test_utils::create_test_user;

    #[test]
    fn test_subscription_tier_storage_limits() {
        assert_eq!(SubscriptionTier::Free.storage_limit(), 10 * 1024 * 1024 * 1024);
        assert_eq!(SubscriptionTier::Basic.storage_limit(), 100 * 1024 * 1024 * 1024);
        assert_eq!(SubscriptionTier::Premium.storage_limit(), 1024 * 1024 * 1024 * 1024);
        assert_eq!(SubscriptionTier::Enterprise.storage_limit(), 5 * 1024 * 1024 * 1024 * 1024);
    }

    #[test]
    fn test_subscription_tier_costs() {
        assert_eq!(SubscriptionTier::Free.cost(), 0);
        assert_eq!(SubscriptionTier::Basic.cost(), 299);
        assert_eq!(SubscriptionTier::Premium.cost(), 999);
        assert_eq!(SubscriptionTier::Enterprise.cost(), 4999);
    }

    #[test]
    fn test_user_storage_validation() {
        let mut user = create_test_user();
        
        // User should have free tier by default
        assert_eq!(user.tier, SubscriptionTier::Free);
        assert_eq!(user.storage_limit, SubscriptionTier::Free.storage_limit());
        
        // Test storage validation
        user.storage_used = 5 * 1024 * 1024 * 1024; // 5GB
        assert!(user.storage_used < user.storage_limit);
        
        user.storage_used = 15 * 1024 * 1024 * 1024; // 15GB
        assert!(user.storage_used > user.storage_limit);
    }

    #[test]
    fn test_user_tier_upgrade() {
        let mut user = create_test_user();
        
        // Upgrade to Premium
        user.tier = SubscriptionTier::Premium;
        user.storage_limit = user.tier.storage_limit();
        
        assert_eq!(user.tier, SubscriptionTier::Premium);
        assert_eq!(user.storage_limit, SubscriptionTier::Premium.storage_limit());
        
        // Verify storage used is still the same
        assert_eq!(user.storage_used, 0);
    }

    #[test]
    fn test_user_serialization() {
        let user = create_test_user();
        
        // Test serialization
        let serialized = serde_json::to_string(&user).unwrap();
        assert!(serialized.contains("test-user-123"));
        assert!(serialized.contains("test@example.com"));
        assert!(serialized.contains("Free"));
        
        // Test deserialization
        let deserialized: User = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized.id, user.id);
        assert_eq!(deserialized.email, user.email);
        assert_eq!(deserialized.tier, user.tier);
        
        // Auth0 ID should not be serialized
        assert!(!serialized.contains("auth0_id"));
    }

    #[test]
    fn test_user_validation() {
        let user = create_test_user();
        
        // Email should be valid
        assert!(validator::validate_email(&user.email));
        
        // ID should be a valid UUID format (if using UUIDs)
        // For now, just check it's not empty
        assert!(!user.id.is_empty());
    }
}