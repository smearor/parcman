//! [`TextRing`] - the circle a curved text runs on.

use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;

/// The ring a curved text runs on - center, radius and the arc
/// angle the run centers on.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TextRing {
    /// The circle's midpoint - the board's center.
    pub center: Vec2<Pixels>,
    /// The circle's radius in pixels.
    pub radius: f64,
    /// The arc angle the text centers on.
    pub at: f64,
}
