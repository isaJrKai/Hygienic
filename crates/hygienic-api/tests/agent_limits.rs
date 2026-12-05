use hygienic_api::auth::agent::hash_token;

#[test]
fn token_hash_is_deterministic_and_does_not_store_plaintext() {
    let token = "hyg_agent_example-secret";
    let first = hash_token(token);
    let second = hash_token(token);

    assert_eq!(first, second);
    assert_eq!(first.len(), 32);
    assert_ne!(first, token.as_bytes());
}
