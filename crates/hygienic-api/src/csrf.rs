use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use hmac::{Hmac, Mac};
use rand::RngCore;
use sha2::Sha256;
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;

pub fn key_from_env() -> Result<Vec<u8>, anyhow::Error> {
    let encoded = std::env::var("WEB_CSRF_KEY")?;
    let key = URL_SAFE_NO_PAD.decode(encoded.trim())?;
    anyhow::ensure!(
        key.len() >= 32,
        "WEB_CSRF_KEY must decode to at least 32 bytes"
    );
    Ok(key)
}

pub fn issue(key: &[u8]) -> (String, String) {
    let mut raw = [0_u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut raw);
    let cookie_value = URL_SAFE_NO_PAD.encode(raw);
    let form_value = sign(key, &cookie_value);
    (cookie_value, form_value)
}

pub fn sign(key: &[u8], value: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts keys of any length");
    mac.update(value.as_bytes());
    URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes())
}

pub fn verify(key: &[u8], cookie_value: &str, form_value: &str) -> bool {
    let expected = sign(key, cookie_value);
    expected.as_bytes().ct_eq(form_value.as_bytes()).into()
}

#[cfg(test)]
mod tests {
    use super::{issue, sign, verify};

    #[test]
    fn csrf_token_is_bound_to_random_cookie_value() {
        let key = [7_u8; 32];
        let (cookie, signature) = issue(&key);
        assert!(verify(&key, &cookie, &signature));
        assert!(!verify(&key, "another-cookie", &signature));
        assert!(!verify(&[8_u8; 32], &cookie, &signature));
        assert_eq!(sign(&key, &cookie), signature);
    }
}
