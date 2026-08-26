use crate::error::AppError;
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::Argon2;
use rand::RngCore;
use zeroize::Zeroize;

pub const SALT_LEN: usize = 16;
pub const NONCE_LEN: usize = 12;

/// Išveda 256-bit AES raktą iš slaptažodžio naudojant Argon2id
pub fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; 32], AppError> {
    let mut key = [0u8; 32];
    let argon2 = Argon2::default();
    argon2
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| AppError::Crypto(format!("Raktų išvedimo klaida: {}", e)))?;
    Ok(key)
}

/// Užšifruoja duomenis su Argon2id + AES-256-GCM
/// Konteinerio struktūra: [16B Salt] + [12B Nonce] + [Užšifruoti duomenys + 16B Auth Tag]
pub fn encrypt_bytes(data: &[u8], password: &str) -> Result<Vec<u8>, AppError> {
    let mut salt = [0u8; SALT_LEN];
    rand::thread_rng().fill_bytes(&mut salt);

    let mut key = derive_key(password, &salt)?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| AppError::Crypto(format!("AES inicializavimo klaida: {}", e)))?;

    let mut nonce_bytes = [0u8; NONCE_LEN];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, data)
        .map_err(|e| AppError::Crypto(format!("Šifravimo klaida: {}", e)))?;

    key.zeroize();

    let mut result = Vec::with_capacity(SALT_LEN + NONCE_LEN + ciphertext.len());
    result.extend_from_slice(&salt);
    result.extend_from_slice(&nonce_bytes);
    result.extend_from_slice(&ciphertext);

    Ok(result)
}

/// Iššifruoja Argon2id + AES-256-GCM konteinerį
pub fn decrypt_bytes(encrypted_data: &[u8], password: &str) -> Result<Vec<u8>, AppError> {
    if encrypted_data.len() < SALT_LEN + NONCE_LEN + 16 {
        return Err(AppError::Crypto("Neteisingas arba pažeistas failo formatas".into()));
    }

    let salt = &encrypted_data[0..SALT_LEN];
    let nonce_bytes = &encrypted_data[SALT_LEN..SALT_LEN + NONCE_LEN];
    let ciphertext = &encrypted_data[SALT_LEN + NONCE_LEN..];

    let mut key = derive_key(password, salt)?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| AppError::Crypto(format!("AES klaida: {}", e)))?;

    let nonce = Nonce::from_slice(nonce_bytes);
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| AppError::Crypto("Neteisingas atsarginės kopijos slaptažodis arba pažeistas failas".into()))?;

    key.zeroize();

    Ok(plaintext)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let secret = b"Sveikas, pasauli! Slapti finansiniai duomenys 2026";
        let password = "SuperSlaptasSlaptazodis123!";

        let encrypted = encrypt_bytes(secret, password).unwrap();
        assert_ne!(&encrypted[..], secret);

        let decrypted = decrypt_bytes(&encrypted, password).unwrap();
        assert_eq!(&decrypted[..], secret);

        // Neteisingas slaptažodis privalo grąžinti klaidą
        let bad_decrypt = decrypt_bytes(&encrypted, "KlaidingasSlaptazodis");
        assert!(bad_decrypt.is_err());
    }
}
