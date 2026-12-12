//! [`AccentColor`] - the Smearor brand colors the actors wear.

use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// One of the five Smearor accent colors - the palette of
/// `design.reactive-graph.io`. The order follows the player
/// assignment: celestial blue and mexican pink first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccentColor {
    /// Celestial blue `#00a1e4`.
    CelestialBlue,
    /// Mexican pink `#dc0073`.
    MexicanPink,
    /// Malachite `#04e762`.
    Malachite,
    /// Selective yellow `#f5b700` - pacman's color.
    SelectiveYellow,
    /// Chartreuse `#89fc00`.
    Chartreuse,
}

impl AccentColor {
    /// Every accent, in the brand's order.
    pub const ALL: [Self; 5] = [Self::CelestialBlue, Self::MexicanPink, Self::Malachite, Self::SelectiveYellow, Self::Chartreuse];

    /// The `#rrggbb` hex triplet of the accent - for SVG, CSS and
    /// other consumers that cannot take the palette name.
    pub const fn as_hex(&self) -> &'static str {
        match self {
            Self::CelestialBlue => "#00a1e4",
            Self::MexicanPink => "#dc0073",
            Self::Malachite => "#04e762",
            Self::SelectiveYellow => "#f5b700",
            Self::Chartreuse => "#89fc00",
        }
    }
}

impl Default for AccentColor {
    /// The first accent color.
    fn default() -> Self {
        Self::CelestialBlue
    }
}

impl Display for AccentColor {
    /// The palette name (`celestial-blue`, `mexican-pink`, ...).
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CelestialBlue => f.write_str("celestial-blue"),
            Self::MexicanPink => f.write_str("mexican-pink"),
            Self::Malachite => f.write_str("malachite"),
            Self::SelectiveYellow => f.write_str("selective-yellow"),
            Self::Chartreuse => f.write_str("chartreuse"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AccentColor;

    #[test]
    fn every_accent_maps_to_a_hex_triplet() {
        for accent in AccentColor::ALL {
            let hex = accent.as_hex();
            assert_eq!(hex.len(), 7);
            assert!(hex.starts_with('#'));
        }
    }
}
