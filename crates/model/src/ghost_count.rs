//! [`GhostCount`] - how many hunters chase pacman.

use crate::GhostKind;
use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// The hunter count - `1..=4`, the menu's toggle group. At least
/// Blinky always hunts.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct GhostCount(pub u8);

impl GhostCount {
    /// At least one hunter.
    pub const MIN: u8 = 1;
    /// Every kind there is.
    pub const MAX: u8 = GhostKind::ALL.len() as u8;

    /// The count clamped into the playable range.
    pub fn clamped(&self) -> Self {
        Self(self.0.clamp(Self::MIN, Self::MAX))
    }
}

impl Display for GhostCount {
    /// The hunter count.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
