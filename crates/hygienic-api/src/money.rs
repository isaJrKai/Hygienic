use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Ugx(pub i64);

impl Ugx {
    pub fn new(value: i64) -> Result<Self, &'static str> {
        if value < 0 {
            Err("UGX amount cannot be negative")
        } else {
            Ok(Self(value))
        }
    }
    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }
    pub fn checked_mul_qty(self, qty: i32) -> Option<Self> {
        if qty < 0 {
            None
        } else {
            self.0.checked_mul(i64::from(qty)).map(Self)
        }
    }
    pub fn commission_bps(subtotal: Self, bps: i32) -> Option<Self> {
        if bps < 0 {
            return None;
        }
        subtotal
            .0
            .checked_mul(i64::from(bps))
            .map(|v| Self(v / 10_000))
    }
}
