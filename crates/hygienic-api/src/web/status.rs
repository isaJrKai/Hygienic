//! Centralized public wording for payment states.
pub fn payment_label(status: &str) -> &'static str {
    match status {
        "paid" => "Payment confirmed",
        "failed" => "Payment did not go through",
        "pending" | "pending_payment" | "initiated" | "processing" => "Waiting for your payment",
        _ => "Payment status unavailable",
    }
}

pub fn order_label(status: &str) -> &'static str {
    match status {
        "pending_payment" => "Waiting for your payment",
        "paid" => "Payment confirmed",
        "cod_confirmed" => "Confirmed, pay on delivery",
        "packing" => "Shop is packing",
        "out_for_delivery" => "On the way",
        "delivered" => "Delivered",
        "cancelled" => "Cancelled",
        "failed" => "Payment did not go through",
        "refunded" => "Refunded",
        _ => "Order status unavailable",
    }
}

pub fn order_status_class(status: &str) -> &'static str {
    match status {
        "pending_payment" => "warning",
        "paid" | "cod_confirmed" | "delivered" => "success",
        "failed" | "cancelled" => "danger",
        _ => "neutral",
    }
}

pub fn booking_label(status: &str) -> &'static str {
    match status {
        "pending_payment" => "Waiting for your payment",
        "confirmed" => "Confirmed",
        "in_progress" => "In progress",
        "completed" => "Completed",
        "no_show" => "Missed",
        "cancelled" => "Cancelled",
        "failed" => "Payment did not go through",
        _ => "Booking status unavailable",
    }
}

pub fn booking_status_class(status: &str) -> &'static str {
    match status {
        "pending_payment" => "warning",
        "confirmed" | "in_progress" | "completed" => "success",
        "failed" | "cancelled" | "no_show" => "danger",
        _ => "neutral",
    }
}

#[cfg(test)]
mod tests {
    use super::{order_label, payment_label};
    #[test]
    fn pending_payment_never_uses_success_language() {
        let label = payment_label("pending_payment");
        assert_eq!(label, "Waiting for your payment");
        assert!(!label.to_ascii_lowercase().contains("paid"));
        assert!(!label.to_ascii_lowercase().contains("confirmed"));
        assert!(!label.to_ascii_lowercase().contains("successful"));
    }
    #[test]
    fn pending_order_never_uses_success_language() {
        let label = order_label("pending_payment");
        assert_eq!(label, "Waiting for your payment");
        assert!(!label.to_ascii_lowercase().contains("paid"));
        assert!(!label.to_ascii_lowercase().contains("confirmed"));
    }
    #[test]
    fn verified_payment_uses_confirmed_wording() {
        assert_eq!(payment_label("paid"), "Payment confirmed");
    }
}

