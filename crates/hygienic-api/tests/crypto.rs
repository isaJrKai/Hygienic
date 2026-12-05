use base64::{engine::general_purpose::STANDARD, Engine};
use hygienic_api::crypto::ContentCipher;
use std::sync::Mutex;

static ENV_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn encrypted_content_round_trips_and_uses_random_nonces() {
    let _guard = ENV_LOCK.lock().expect("encryption env lock");
    std::env::set_var(
        "CONTENT_ENCRYPTION_KEY_V1",
        STANDARD.encode([7u8; 32]),
    );

    let cipher = ContentCipher::from_env().unwrap();
    let (first, version) = cipher.encrypt("private consultation").unwrap();
    let (second, _) = cipher.encrypt("private consultation").unwrap();

    assert_ne!(first, second);
    assert_eq!(
        cipher.decrypt(&first, version).unwrap(),
        "private consultation"
    );
}

#[test]
fn altered_ciphertext_is_rejected() {
    let _guard = ENV_LOCK.lock().expect("encryption env lock");
    std::env::set_var(
        "CONTENT_ENCRYPTION_KEY_V1",
        STANDARD.encode([8u8; 32]),
    );

    let cipher = ContentCipher::from_env().unwrap();
    let (mut blob, version) = cipher.encrypt("sensitive").unwrap();
    let last = blob.len() - 1;
    blob[last] ^= 1;

    assert!(cipher.decrypt(&blob, version).is_err());
}
