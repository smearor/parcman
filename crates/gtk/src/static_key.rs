//! [`StaticKey`] - the cache key of the static maze layer.

use parcman_model::Arena;
use parcman_model::MazeSpec;
use smearor_commons_color::Alpha;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;

/// Everything the static maze layer depends on - a cache key:
/// backdrop, walls, house and portal markers only change when one
/// of these does, so the worker re-rasterizes just on resizes,
/// level switches and config picks.
#[derive(Clone, Copy, PartialEq)]
pub struct StaticKey {
    /// The drawing surface extent - the raster resolution.
    pub extent: Vec2<Pixels>,
    /// The laid-out arena (ring radii, corridor pitch).
    pub arena: Arena,
    /// The maze's shape spec (rings, spokes, seed).
    pub spec: MazeSpec,
    /// The wall stroke fraction.
    pub wall_fraction: Fraction,
    /// The backdrop/board opacity.
    pub opacity: Alpha,
}
