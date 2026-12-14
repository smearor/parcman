//! [`VsSitOut`] - the versus bench rule.

use serde::Deserialize;
use serde::Serialize;

/// Whether an eaten player ghost stays benched in the house for
/// the rest of the level - the versus rule that punishes a sloppy
/// hunt. Off, the ghost releases back under its player's thumb.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VsSitOut {
    /// The bench is on - eaten player ghosts wait the level out.
    #[default]
    On,
    /// The bench is off - eaten player ghosts re-release as usual.
    Off,
}

impl VsSitOut {
    /// All variants in card-toggle order.
    pub const ALL: [Self; 2] = [Self::Off, Self::On];

    /// Whether the bench is on.
    pub fn enabled(self) -> bool {
        self == Self::On
    }

    /// The variant's position in [`Self::ALL`].
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|variant| *variant == self).unwrap_or_default()
    }

    /// The variant at `index` in [`Self::ALL`] - the default out
    /// of bounds.
    pub fn at(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or_default()
    }
}
