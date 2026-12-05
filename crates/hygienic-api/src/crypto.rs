use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Key, Nonce,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use rand::RngCore;
use zeroize::Zeroizing;

use crate::error::ApiError;

pub const CURRENT_KEY_VERSION: i16 = 1;
const NONCE_LEN: usize = 12;

#[derive(Clone)]
pub struct ContentCipher {
    keys: Vec<(i16, Zeroizing<Vec<u8>>)>,
}

impl ContentCipher {
    /// Loads every configured key version. Version 1 is mandatory.
    pub fn from_env() -> anyhow::Result<Self> {
        let mut keys = Vec::new();

        for version in 1..=9i16 {
            let var = format!("CONTENT_ENCRYPTION_KEY_V{version}");
            if let Ok(value) = std::env::var(&var) {
                let raw = B64
                    .decode(value.trim())
                    .map_err(|_| anyhow::anyhow!("{var} must be base64"))?;
                if raw.len() != 32 {
                    anyhow::bail!("{var} must decode to exactly 32 bytes");
                }
                keys.push((version, Zeroizing::new(raw)));
            }
        }

        if !keys.iter().any(|(v, _)| *v == CURRENT_KEY_VERSION) {
            anyhow::bail!("CONTENT_ENCRYPTION_KEY_V1 is required");
        }

        Ok(Self { keys })
    }

    fn key_for(&self, version: i16) -> Result<&[u8], ApiError> {
        self.keys
            .iter()
            .find(|(v, _)| *v == version)
            .map(|(_, k)| k.as_slice())
            .ok_or_else(|| {
                ApiError::Internal(anyhow::anyhow!(
                    "encryption key version {version} is not loaded"
                ))
            })
    }

    /// Returns nonce || ciphertext || tag.
    pub fn encrypt(&self, plaintext: &str) -> Result<(Vec<u8>, i16), ApiError> {
        let key_bytes = self.key_for(CURRENT_KEY_VERSION)?;
        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key_bytes));

        let mut nonce_bytes = [0u8; NONCE_LEN];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = cipher
            .encrypt(nonce, plaintext.as_bytes())
            .map_err(|_| ApiError::Internal(anyhow::anyhow!("encryption failed")))?;

        let mut out = Vec::with_capacity(NONCE_LEN + ciphertext.len());
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&ciphertext);

        Ok((out, CURRENT_KEY_VERSION))
    }

    pub fn decrypt(&self, blob: &[u8], version: i16) -> Result<String, ApiError> {
        if blob.len() <= NONCE_LEN {
            return Err(ApiError::Internal(anyhow::anyhow!(
                "ciphertext is too short"
            )));
        }

        let key_bytes = self.key_for(version)?;
        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key_bytes));
        let nonce = Nonce::from_slice(&blob[..NONCE_LEN]);

        let plaintext = Zeroizing::new(
            cipher
                .decrypt(nonce, &blob[NONCE_LEN..])
                .map_err(|_| ApiError::Internal(anyhow::anyhow!("decryption failed")))?,
        );

        String::from_utf8(plaintext.to_vec()).map_err(|_| {
            ApiError::Internal(anyhow::anyhow!("decrypted content is not valid UTF-8"))
        })
    }
}
