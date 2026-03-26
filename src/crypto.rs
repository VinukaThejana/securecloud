use crate::config::ENV;
use crate::error::{AppError, AppErrorOptionExt, AppErrorResultExt};
use aes_gcm::aead::rand_core::RngCore;
use aes_gcm::{
    Aes256Gcm, Key, Nonce,
    aead::{Aead, KeyInit, OsRng},
};
use anyhow::{Context, Result, anyhow};

pub struct Encrypted {
    pub ciphertext: String,
    pub nonce: String,
}

pub fn encrypt(key_bytes: &[u8; 32], plaintext: &str) -> Result<Encrypted, AppError> {
    let key = Key::<Aes256Gcm>::from_slice(key_bytes);
    let cipher = Aes256Gcm::new(key);

    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext_bytes = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| anyhow!("encryption failed: {}", e))?;

    Ok(Encrypted {
        ciphertext: hex::encode(ciphertext_bytes),
        nonce: hex::encode(nonce_bytes),
    })
}

pub fn decrypt(
    key_bytes: &[u8; 32],
    ciphertext_hex: &str,
    nonce_hex: &str,
) -> Result<String, AppError> {
    let key = Key::<Aes256Gcm>::from_slice(key_bytes);
    let cipher = Aes256Gcm::new(key);

    let ciphertext_bytes = hex::decode(ciphertext_hex)
        .context("fialed to hex-decode ciphertext")
        .into_unauthorized()?;
    let nonce_bytes = hex::decode(nonce_hex)
        .context("failed to hex-decode nonce")
        .into_unauthorized()?;

    (nonce_bytes.len() == 12)
        .then_some(())
        .unauthorized_msg(&format!(
            "invalid nonce length: expected 12 bytes, got {} bytes",
            nonce_bytes.len()
        ))?;

    let nonce = Nonce::from_slice(&nonce_bytes);

    let plaintext_bytes = cipher
        .decrypt(nonce, ciphertext_bytes.as_ref())
        .map_err(|_| anyhow!("decryption failed: authentication tag mismatch or corrupted data"))
        .into_unauthorized()?;

    Ok(String::from_utf8(plaintext_bytes).context("decrypted bytes are not valid UTF-8")?)
}

pub fn load_master_key() -> Result<[u8; 32], AppError> {
    let hex_str = &*ENV.master_key;
    let bytes = hex::decode(hex_str).context("failed to hex-decode master key")?;
    Ok(bytes
        .try_into()
        .map_err(|_| anyhow!("master key must be exactly 32 bytes (64 hex characters)",))?)
}
