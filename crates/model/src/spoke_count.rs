//! [`SpokeCount`] - how many angular sectors cut the rings.

use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// The number of angular sectors - even and `>= 8` for the mirrored
/// wall generation and the four scatter corners. Distinct from
/// [`SpokeIndex`](crate::SpokeIndex), which names one spoke's
/// position.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SpokeCount(pub u8);

impl SpokeCount {
    /// The fewest playable sectors.
    pub const MIN: u8 = 8;

    /// The count normalized: at least [`MIN`](Self::MIN), always
    /// even.
    pub fn clamped(&self) -> Self {
        Self(self.0.max(Self::MIN) & !1)
    }
}

impl Display for SpokeCount {
    /// The sector count.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
