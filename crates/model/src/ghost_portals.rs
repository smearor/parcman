//! [`GhostPortals`] - whether the hunters may use the portal edges.

use serde::Deserialize;
use serde::Serialize;

/// The portal policy for ghosts - pacman always teleports, his
/// escape lanes are never affected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GhostPortals {
    /// Ghosts never teleport - the portals are pacman's alone.
    Off,
    /// Every hunter may teleport like pacman.
    On,
    /// The hunters' teleport unlocks as the difficulty rises -
    /// levels 3 and up.
    Dynamic,
}

impl GhostPortals {
    /// Whether ghosts may teleport on `level`.
    pub fn allowed_at(&self, level: u16) -> bool {
        match self {
            Self::Off => false,
            Self::On => true,
            Self::Dynamic => level >= 3,
        }
    }
}

impl Default for GhostPortals {
    /// The easy default: ghosts keep out of the portals.
    fn default() -> Self {
        Self::Off
    }
}
