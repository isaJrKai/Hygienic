use hygienic_api::phone::{network_for, normalise_ug};

#[test]
fn normalises_ugandan_numbers() {
    assert_eq!(
        normalise_ug("0700 000 001").unwrap(),
        "+256700000001"
    );
    assert_eq!(
        normalise_ug("256 770 000 001").unwrap(),
        "+256770000001"
    );
    assert!(normalise_ug("123").is_err());
}

#[test]
fn detects_common_mobile_money_networks() {
    assert_eq!(network_for("+256770000001"), Some("mtn"));
    assert_eq!(network_for("+256700000001"), Some("airtel"));
}
