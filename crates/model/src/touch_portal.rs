//! [`TouchPortal`] - the touch-portal touch power.

use serde::Deserialize;
use serde::Serialize;

/// Whether two simultaneous touches may open a temporary portal between their spots - pacman teleports across it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TouchPortal {
    /// The power is off - touches steer only.
    #[default]
    Off,
    /// The power answers its touch gesture.
    On,
}

impl TouchPortal {
    /// All variants in card-toggle order.
    pub const ALL: [Self; 2] = [Self::Off, Self::On];

    /// Whether the power is on.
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
