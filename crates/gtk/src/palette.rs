//! The Smearor palette and the board's derived colors.

use parcman_model::AccentColor;
use smearor_commons_color::Color;
use smearor_commons_color::StaticPalette;
use smearor_commons_color::palette_definition;
use smearor_commons_color::static_palette;

palette_definition! {
    /// The five Smearor brand colors (see design.reactive-graph.io).
    pub enum SmearorColor {
        /// Celestial blue `#00a1e4`.
        CelestialBlue => "celestial-blue",
        /// Mexican pink `#dc0073`.
        MexicanPink => "mexican-pink",
        /// Malachite `#04e762`.
        Malachite => "malachite",
        /// Selective yellow `#f5b700`.
        SelectiveYellow => "selective-yellow",
        /// Chartreuse `#89fc00`.
        Chartreuse => "chartreuse"
    }
}

/// The sRGB values of the [`SmearorColor`] slots.
static SMEAROR: StaticPalette<SmearorColor, f64> = static_palette! {
    SmearorColor::CelestialBlue => Color::<f64>::new(0.0, 161.0 / 255.0, 228.0 / 255.0),
    SmearorColor::MexicanPink => Color::<f64>::new(220.0 / 255.0, 0.0, 115.0 / 255.0),
    SmearorColor::Malachite => Color::<f64>::new(4.0 / 255.0, 231.0 / 255.0, 98.0 / 255.0),
    SmearorColor::SelectiveYellow => Color::<f64>::new(245.0 / 255.0, 183.0 / 255.0, 0.0),
    SmearorColor::Chartreuse => Color::<f64>::new(137.0 / 255.0, 252.0 / 255.0, 0.0),
};

/// The Smearor color an [`AccentColor`] names.
pub fn smearor(accent: AccentColor) -> Color<f64> {
    let slot = match accent {
        AccentColor::CelestialBlue => SmearorColor::CelestialBlue,
        AccentColor::MexicanPink => SmearorColor::MexicanPink,
        AccentColor::Malachite => SmearorColor::Malachite,
        AccentColor::SelectiveYellow => SmearorColor::SelectiveYellow,
        AccentColor::Chartreuse => SmearorColor::Chartreuse,
    };
    SMEAROR.get_or(&slot, Color::<f64>::WHITE)
}

/// The parts of the board's palette that are not brand accents.
#[derive(Debug, Clone, Copy)]
pub struct Board;

impl Board {
    /// The backdrop disc - near-black with a blue cast.
    pub const BACKDROP: Color<f64> = Color::<f64>::new(0.02, 0.03, 0.09);
    /// The wall stroke - celestial blue, the maze's ink.
    pub const WALL: Color<f64> = Color::<f64>::new(0.0, 0.38, 0.85);
    /// The wide, faint glow under the wall stroke.
    pub const WALL_GLOW: Color<f64> = Color::<f64>::new(0.0, 0.63, 0.89);
    /// The faint guide stroke along open corridors.
    pub const GUIDE: Color<f64> = Color::<f64>::new(0.09, 0.13, 0.25);
    /// The dot color - pale warm white.
    pub const DOT: Color<f64> = Color::<f64>::new(1.0, 0.92, 0.75);
    /// The energizer color - selective yellow like pacman.
    pub const ENERGIZER: Color<f64> = Color::<f64>::new(1.0, 0.86, 0.35);
    /// The frightened ghost body - deep arcade blue.
    pub const FRIGHTENED: Color<f64> = Color::<f64>::new(0.13, 0.15, 0.9);
    /// The frightened ghost's warning flash - pale.
    pub const FRIGHTENED_FLASH: Color<f64> = Color::<f64>::new(0.85, 0.85, 1.0);
    /// The eye whites and pupils.
    pub const EYE_WHITE: Color<f64> = Color::<f64>::new(0.95, 0.97, 1.0);
    /// The pupils.
    pub const EYE_INK: Color<f64> = Color::<f64>::new(0.1, 0.2, 0.9);
    /// The HUD text color.
    pub const INK: Color<f64> = Color::<f64>::new(0.9, 0.93, 1.0);
    /// The house door color - mexican pink, the gate the eyes pass.
    pub const DOOR: Color<f64> = Color::<f64>::new(220.0 / 255.0, 0.0, 115.0 / 255.0);
    /// The house annulus' stage fill - a hair lighter than the
    /// backdrop so the ring reads as a surface.
    pub const HOUSE: Color<f64> = Color::<f64>::new(0.05, 0.07, 0.16);
}
