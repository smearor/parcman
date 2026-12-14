//! [`BoardRotate`] - the two-finger board twist.

use serde::Deserialize;
use serde::Serialize;

/// Whether two free fingers may twist the board's view - a purely
/// visual rotation pulling the labyrinth toward one side of the
/// table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BoardRotate {
    /// The power is off - the board stays upright.
    #[default]
    Off,
    /// The power answers a two-finger twist.
    On,
}

impl BoardRotate {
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
