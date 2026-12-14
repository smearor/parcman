//! [`PlayerCount`] - how many seats sit around the board.

use crate::GhostKind;
use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// The players at the table - `1..=5`: pacman plus as many ghost
/// players. `1` is the solo game against the machine's hunters.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PlayerCount(pub u8);

impl PlayerCount {
    /// The solo game - pacman alone.
    pub const MIN: u8 = 1;
    /// pacman plus one player per ghost kind.
    pub const MAX: u8 = GhostKind::ALL.len() as u8 + 1;

    /// The count clamped into the playable range.
    pub fn clamped(&self) -> Self {
        Self(self.0.clamp(Self::MIN, Self::MAX))
    }
}

impl Display for PlayerCount {
    /// The player count.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
