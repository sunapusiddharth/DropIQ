#[cfg(test)]
mod encryption_tests {
    use super::*;
    use terabox_storage::utils::crypto::{encrypt_data, decrypt_data};
    use test_utils::{create_test_data, test_encryption_roundtrip};

    #[test]
    fn test_encryption_decryption_roundtrip() {
        test_encryption_roundtrip();
    }

    #[test]
    fn test_encryption_with_different_keys() {
        let key1 = b"very-secret-key-that-is-32-bytes!";
        let key2 = b"different-secret-key-that-is-32-b";
        let test_data = create_test_data();
        
        // Encrypt with key1
        let encrypted = encrypt_data(&test_data, key1).unwrap();
        
        // Try to decrypt with key2 - should fail
        let result = decrypt_data(&encrypted, key2);
        assert!(result.is_err());
    }

    #[test]
    fn test_encryption_tampered_data() {
        let key = b"very-secret-key-that-is-32-bytes!";
        let test_data = create_test_data();
        
        // Encrypt
        let mut encrypted = encrypt_data(&test_data, key).unwrap();
        
        // Tamper with the encrypted data
        if encrypted.len() > 20 {
            encrypted[15] = encrypted[15].wrapping_add(1);
        }
        
        // Try to decrypt - should fail due to authentication
        let result = decrypt_data(&encrypted, key);
        assert!(result.is_err());
    }

    #[test]
    fn test_encryption_empty_data() {
        let key = b"very-secret-key-that-is-32-bytes!";
        let empty_data = Bytes::from("");
        
        // Encrypt empty data
        let encrypted = encrypt_data(&empty_data, key).unwrap();
        
        // Decrypt
        let decrypted = decrypt_data(&encrypted, key).unwrap();
        
        // Verify
        assert_eq!(empty_data, decrypted);
    }

    #[test]
    fn test_encryption_large_data() {
        let key = b"very-secret-key-that-is-32-bytes!";
        
        // Create 1MB of test data
        let mut large_data = Vec::with_capacity(1024 * 1024);
        for i in 0..1024 * 1024 {
            large_data.push((i % 256) as u8);
        }
        let large_data = Bytes::from(large_data);
        
        // Encrypt
        let encrypted = encrypt_data(&large_data, key).unwrap();
        
        // Decrypt
        let decrypted = decrypt_data(&encrypted, key).unwrap();
        
        // Verify
        assert_eq!(large_data, decrypted);
    }
}