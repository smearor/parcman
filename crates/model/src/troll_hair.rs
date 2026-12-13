//! [`TrollHair`] - whether the actors wear the troll hair.

use serde::Deserialize;
use serde::Serialize;

/// Whether the actors wear the troll hair - the brand's mascot
/// look on pacman's head and the ghosts' domes, like the icon
/// set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrollHair {
    /// Bare heads - the classic arcade look.
    Off,
    /// The troll hair sits on pacman and every ghost.
    #[default]
    On,
}

impl TrollHair {
    /// All variants in card-toggle order.
    pub const ALL: [Self; 2] = [Self::Off, Self::On];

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
