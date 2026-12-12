//! [`GhostKind`] - the four ghosts and their personalities.

use crate::AccentColor;
use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// Which of the four ghosts a body is - like the arcade original
/// each kind hunts differently: Blinky chases, Pinky ambushes,
/// Inky flanks and Clyde retreats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GhostKind {
    /// The direct chaser - targets pacman's own node. Wears
    /// mexican pink, the brand's stand-in for arcade red.
    Blinky,
    /// The ambusher - targets ahead of pacman's travel. Wears
    /// chartreuse.
    Pinky,
    /// The flanker - mirrors Blinky through pacman's position.
    /// Wears celestial blue, the arcade cyan.
    Inky,
    /// The shy one - chases from afar, retreats when close. Wears
    /// malachite.
    Clyde,
}

impl GhostKind {
    /// Every ghost, in spawn order.
    pub const ALL: [Self; 4] = [Self::Blinky, Self::Pinky, Self::Inky, Self::Clyde];

    /// The kind's index in `ALL` - a stable slot for arrays.
    pub fn index(&self) -> usize {
        match self {
            Self::Blinky => 0,
            Self::Pinky => 1,
            Self::Inky => 2,
            Self::Clyde => 3,
        }
    }

    /// The accent the ghost wears.
    pub fn accent(&self) -> AccentColor {
        match self {
            Self::Blinky => AccentColor::MexicanPink,
            Self::Pinky => AccentColor::Chartreuse,
            Self::Inky => AccentColor::CelestialBlue,
            Self::Clyde => AccentColor::Malachite,
        }
    }
}

impl Display for GhostKind {
    /// The ghost's name (`blinky`, `pinky`, `inky`, `clyde`).
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Blinky => f.write_str("blinky"),
            Self::Pinky => f.write_str("pinky"),
            Self::Inky => f.write_str("inky"),
            Self::Clyde => f.write_str("clyde"),
        }
    }
}
