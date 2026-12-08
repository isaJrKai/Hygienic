//! Centralized public wording for payment states.
pub fn payment_label(status: &str) -> &'static str {
    match status {
        "paid" => "Payment confirmed",
        "failed" => "Payment did not go through",
        "pending" | "pending_payment" | "initiated" | "processing" => "Waiting for your payment",
        _ => "Payment status unavailable",
    }
}

#[cfg(test)]
mod tests {
    use super::payment_label;

    #[test]
    fn pending_payment_never_uses_success_language() {
        let label = payment_label("pending_payment");
        assert_eq!(label, "Waiting for your payment");
        assert!(!label.to_ascii_lowercase().contains("paid"));
        assert!(!label.to_ascii_lowercase().contains("confirmed"));
        assert!(!label.to_ascii_lowercase().contains("successful"));
    }

    #[test]
    fn verified_payment_uses_confirmed_wording() {
        assert_eq!(payment_label("paid"), "Payment confirmed");
    }
}
