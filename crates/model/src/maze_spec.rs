//! [`MazeSpec`] - what a generated maze looks like.

use crate::DoorCount;
use crate::MazeSeed;
use crate::RingCount;
use crate::SpokeCount;
use serde::Deserialize;
use serde::Serialize;

/// The parameters a [`Maze`] is generated from: `rings` concentric
/// corridor rings cut by `spokes` radial corridors, walls removed
/// deterministically from `seed`.
///
/// [`Maze`]: crate::Maze
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MazeSpec {
    /// The number of concentric corridor rings (without the ghost
    /// house at the center) - `3..=10` are playable.
    pub rings: RingCount,
    /// The number of angular sectors - must be even and `>= 8` for
    /// the mirrored wall generation and the four scatter corners.
    pub spokes: SpokeCount,
    /// The ghost house's exits - evenly spaced doors on the inner
    /// ring, at most `spokes` many. Bounded by the ghost count.
    pub doors: DoorCount,
    /// The wall pattern's seed - per level.
    pub seed: MazeSeed,
}

impl MazeSpec {
    /// The spec for `level` - the board grows a ring every few
    /// levels, the seed always changes.
    pub fn for_level(level: u16) -> Self {
        Self {
            rings: RingCount((5 + u8::try_from(level.saturating_sub(1) / 3).unwrap_or(0)).min(8)),
            spokes: SpokeCount(16),
            doors: DoorCount(4),
            seed: MazeSeed::for_level(level),
        }
    }
}

impl Default for MazeSpec {
    /// The level-1 board: 5 rings, 16 spokes.
    fn default() -> Self {
        Self::for_level(1)
    }
}
