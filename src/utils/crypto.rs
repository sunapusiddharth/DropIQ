use chacha20poly1305::{
    aead::{Aead, KeyInit, OsRng},
    ChaCha20Poly1305, Key, Nonce,
};
use std::io::{Error, ErrorKind};

pub fn encrypt_data(data: &[u8], key: &[u8]) -> Result<Vec<u8>, Error> {
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let nonce = ChaCha20Poly1305::generate_nonce(&mut OsRng);

    let ciphertext = cipher
        .encrypt(&nonce, data)
        .map_err(|e| Error::new(ErrorKind::Other, e))?;

    // Prepend nonce to ciphertext
    let mut result = nonce.to_vec();
    result.extend(ciphertext);

    Ok(result)
}

pub fn decrypt_data(data: &[u8], key: &[u8]) -> Result<Vec<u8>, Error> {
    if data.len() < 12 {
        return Err(Error::new(ErrorKind::Other, "Data too short"));
    }

    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let nonce = Nonce::from_slice(&data[..12]);
    let ciphertext = &data[12..];

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| Error::new(ErrorKind::Other, e))?;

    Ok(plaintext)
}
