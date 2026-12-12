//! [`RingCount`] - how many concentric corridor rings a board has.

use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// The number of concentric corridor rings - `3..=10` are playable.
/// Distinct from [`RingIndex`](crate::RingIndex), which names one
/// ring's position.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RingCount(pub u8);

impl RingCount {
    /// The fewest playable rings.
    pub const MIN: u8 = 3;
    /// The most playable rings.
    pub const MAX: u8 = 10;

    /// The count clamped into the playable range.
    pub fn clamped(&self) -> Self {
        Self(self.0.clamp(Self::MIN, Self::MAX))
    }
}

impl Display for RingCount {
    /// The ring count.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
