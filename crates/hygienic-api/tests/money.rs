use hygienic_api::money::Ugx;

#[test]
fn accepts_non_negative_whole_ugx() {
    assert_eq!(Ugx::new(0), Ok(Ugx(0)));
    assert_eq!(Ugx::new(12_500), Ok(Ugx(12_500)));
    assert!(Ugx::new(-1).is_err());
}

#[test]
fn checked_arithmetic_rejects_overflow() {
    assert_eq!(Ugx(12).checked_add(Ugx(8)), Some(Ugx(20)));
    assert_eq!(Ugx(i64::MAX).checked_add(Ugx(1)), None);
    assert_eq!(Ugx(250).checked_mul_qty(4), Some(Ugx(1_000)));
    assert_eq!(Ugx(250).checked_mul_qty(-1), None);
    assert_eq!(Ugx(i64::MAX).checked_mul_qty(2), None);
}

#[test]
fn commission_uses_basis_points_and_integer_shillings() {
    assert_eq!(Ugx::commission_bps(Ugx(100_000), 1_000), Some(Ugx(10_000)));
    assert_eq!(Ugx::commission_bps(Ugx(111), 1_000), Some(Ugx(11)));
    assert_eq!(Ugx::commission_bps(Ugx(100), -1), None);
}

#[test]
fn serialises_as_an_integer_not_a_decimal_string() {
    assert_eq!(serde_json::to_string(&Ugx(25_500)).unwrap(), "25500");
    assert_eq!(serde_json::from_str::<Ugx>("25500").unwrap(), Ugx(25_500));
}
