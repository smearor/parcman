//! [`MazeSeed`] - the deterministic seed of a generated maze.

use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// The seed a level's maze layout is generated from - same seed,
/// same maze.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MazeSeed(pub u64);

impl MazeSeed {
    /// The seed for `level` - level 1 is the classic board.
    pub fn for_level(level: u16) -> Self {
        Self(0x9e3779b97f4a7c15u64.wrapping_mul(u64::from(level) + 1))
    }
}

impl Display for MazeSeed {
    /// The seed value.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
