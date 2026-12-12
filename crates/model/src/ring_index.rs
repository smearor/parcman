//! [`RingIndex`] - identifies one concentric corridor ring.

use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// The index of a concentric corridor ring - `0` is the ghost house
/// at the board's center, `1..=rings` are the walkable rings from
/// inside out.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RingIndex(pub u8);

impl RingIndex {
    /// The center node - the ghost house.
    pub const HOUSE: Self = Self(0);

    /// Whether this ring is the ghost house at the center.
    pub fn is_house(&self) -> bool {
        self.0 == 0
    }

    /// The next ring outward - saturates at `u8::MAX`.
    pub fn outward(&self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

impl Display for RingIndex {
    /// The ring number.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
