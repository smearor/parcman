//! [`DoorCount`] - how many exits the ghost house has.

use crate::SpokeCount;
use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// The ghost house's exit count - evenly spaced doors on the inner
/// ring, at most as many as there are hunters and never more than
/// the board's spokes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DoorCount(pub u8);

impl DoorCount {
    /// The count clamped to at least one door, at most `spokes`.
    pub fn clamped(&self, spokes: SpokeCount) -> Self {
        Self(self.0.clamp(1, spokes.0.max(1)))
    }
}

impl Display for DoorCount {
    /// The door count.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
