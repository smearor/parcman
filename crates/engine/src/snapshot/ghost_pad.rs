//! [`GhostPad`] - one versus player's rim control.

use parcman_model::GhostKind;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;

/// A ghost player's steering pad on the board's rim - the puck the
/// finger drags to bend their ghost's direction. `offset` slides
/// the marker off its rest spot while the pad is touched; an
/// inactive pad (a benched or eaten ghost) grays out.
#[derive(Debug, Clone, Copy)]
pub struct GhostPad {
    /// Which ghost this pad owns.
    pub kind: GhostKind,
    /// The pad's rest spot in pixels - radial on the rim.
    pub center: Vec2<Pixels>,
    /// The puck's current displacement off `center` - `ZERO` at
    /// rest or while untouched.
    pub offset: Vec2<Pixels>,
    /// The puck's radius.
    pub radius: Distance<Pixels>,
    /// Whether the pad steers right now - benched and eaten ghosts
    /// park their marker until they play again.
    pub active: bool,
}
