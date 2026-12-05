use rand::{distributions::Uniform, Rng};

const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
pub fn public_order_number() -> String {
    format!("HYG-{}", random_code(6))
}
pub fn public_booking_number() -> String {
    format!("CON-{}", random_code(6))
}
pub fn payment_ref() -> String {
    format!("PAY-{}", random_code(12))
}
pub fn agent_client_id() -> String {
    format!("agt_{}", random_code(24).to_ascii_lowercase())
}
fn random_code(len: usize) -> String {
    let mut rng = rand::thread_rng();
    let range = Uniform::new(0, ALPHABET.len());
    (0..len)
        .map(|_| ALPHABET[rng.sample(range)] as char)
        .collect()
}
