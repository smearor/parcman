//! [`RouteDrawing`] - the drawn-route touch power.

use serde::Deserialize;
use serde::Serialize;

/// Whether a dragged finger lays down a route pacman follows -
/// off steers with the classic pulled string instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RouteDrawing {
    /// The power is off - touches steer pacman directly.
    #[default]
    Off,
    /// The power answers a drawn trace with a waypoint route.
    On,
}

impl RouteDrawing {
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
