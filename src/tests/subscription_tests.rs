#[cfg(test)]
mod subscription_tests {
    use super::*;
    use terabox_storage::models::user::{User, SubscriptionTier};
    use test_utils::create_test_user;

    #[test]
    fn test_subscription_tier_comparison() {
        assert!(SubscriptionTier::Enterprise > SubscriptionTier::Premium);
        assert!(SubscriptionTier::Premium > SubscriptionTier::Basic);
        assert!(SubscriptionTier::Basic > SubscriptionTier::Free);
    }

    #[test]
    fn test_subscription_upgrade_path() {
        let mut user = create_test_user();
        
        // Start with Free tier
        assert_eq!(user.tier, SubscriptionTier::Free);
        assert_eq!(user.storage_limit, SubscriptionTier::Free.storage_limit());
        
        // Upgrade to Basic
        user.tier = SubscriptionTier::Basic;
        user.storage_limit = user.tier.storage_limit();
        assert_eq!(user.tier, SubscriptionTier::Basic);
        assert_eq!(user.storage_limit, SubscriptionTier::Basic.storage_limit());
        
        // Upgrade to Premium
        user.tier = SubscriptionTier::Premium;
        user.storage_limit = user.tier.storage_limit();
        assert_eq!(user.tier, SubscriptionTier::Premium);
        assert_eq!(user.storage_limit, SubscriptionTier::Premium.storage_limit());
        
        // Upgrade to Enterprise
        user.tier = SubscriptionTier::Enterprise;
        user.storage_limit = user.tier.storage_limit();
        assert_eq!(user.tier, SubscriptionTier::Enterprise);
        assert_eq!(user.storage_limit, SubscriptionTier::Enterprise.storage_limit());
    }

    #[test]
    fn test_subscription_downgrade_with_overflow() {
        let mut user = create_test_user();
        
        // Start with Premium tier and use some storage
        user.tier = SubscriptionTier::Premium;
        user.storage_limit = user.tier.storage_limit();
        user.storage_used = 2 * 1024 * 1024 * 1024 * 1024; // 2TB
        
        // Try to downgrade to Basic (100GB limit)
        user.tier = SubscriptionTier::Basic;
        
        // Storage used should exceed the new limit
        assert!(user.storage_used > user.tier.storage_limit());
    }

    #[test]
    fn test_subscription_cost_calculation() {
        // Test monthly costs
        assert_eq!(SubscriptionTier::Free.cost(), 0);
        assert_eq!(SubscriptionTier::Basic.cost(), 299);
        assert_eq!(SubscriptionTier::Premium.cost(), 999);
        assert_eq!(SubscriptionTier::Enterprise.cost(), 4999);
        
        // Test annual costs (assuming 10% discount)
        assert_eq!(SubscriptionTier::Free.cost() * 12, 0);
        assert_eq!((SubscriptionTier::Basic.cost() as f32 * 12 as f32 * 0.9) as i32, 3229);
        assert_eq!((SubscriptionTier::Premium.cost() as f32 * 12 as f32 * 0.9) as i32, 10789);
        assert_eq!((SubscriptionTier::Enterprise.cost() as f32 * 12 as f32 * 0.9) as i32, 53989);
    }

    #[test]
    fn test_subscription_serialization() {
        // Test that all tiers can be serialized and deserialized
        let tiers = vec![
            SubscriptionTier::Free,
            SubscriptionTier::Basic,
            SubscriptionTier::Premium,
            SubscriptionTier::Enterprise,
        ];
        
        for tier in tiers {
            let serialized = serde_json::to_string(&tier).unwrap();
            let deserialized: SubscriptionTier = serde_json::from_str(&serialized).unwrap();
            assert_eq!(tier, deserialized);
        }
    }
}