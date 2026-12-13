//! [`PortalEnds`] - the touch portal's render-side shape.

use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;

/// The touch portal's two open ends in pixels - either end
/// teleports to the other, so the pair carries no direction.
#[derive(Debug, Clone, Copy)]
pub struct PortalEnds {
    /// One open end's board position.
    pub a: Vec2<Pixels>,
    /// The other open end's board position.
    pub b: Vec2<Pixels>,
}
