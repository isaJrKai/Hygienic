use hygienic_api::ids::{agent_client_id, payment_ref, public_booking_number, public_order_number};
use std::collections::HashSet;

#[test]
fn public_identifiers_match_database_constraints() {
    let order = public_order_number();
    let booking = public_booking_number();
    let payment = payment_ref();
    let agent = agent_client_id();

    assert!(order.starts_with("HYG-"));
    assert_eq!(order.len(), 10);
    assert!(booking.starts_with("CON-"));
    assert_eq!(booking.len(), 10);
    assert!(payment.starts_with("PAY-"));
    assert_eq!(payment.len(), 16);
    assert!(agent.starts_with("agt_"));
    assert_eq!(agent.len(), 28);
    for c in order.chars().skip(4).chain(booking.chars().skip(4)) {
        assert!("ABCDEFGHJKLMNPQRSTUVWXYZ23456789".contains(c));
    }
}

#[test]
fn identifier_generator_has_high_cardinality_in_a_large_sample() {
    let values: HashSet<_> = (0..2_000).map(|_| public_order_number()).collect();
    assert!(
        values.len() >= 1_990,
        "unexpectedly high collision rate: {} unique values",
        values.len()
    );
}
