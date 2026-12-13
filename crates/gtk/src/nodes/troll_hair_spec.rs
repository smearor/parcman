//! [`TrollHairSpec`] - one troll-hair draw call's full
//! specification.

use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use std::time::Duration;

/// Everything [`append_troll_hair`](crate::nodes::troll_hair) needs
/// for one strand set - placement, timing, wind and paint.
#[derive(Debug, Clone, Copy)]
pub struct TrollHairSpec {
    /// The dome or head top the strand sits on.
    pub base: Vec2<Pixels>,
    /// The actor's body radius - the authored 150-unit hair scales
    /// by `r / 150`.
    pub r: Distance<Pixels>,
    /// The engine's animation clock the wobble runs on.
    pub anim: Duration,
    /// The wobble phase offset - keeps the actors out of lockstep.
    pub phase: RotationRad,
    /// Where the hair's crown points - the actor's "up" (pacman's
    /// is left of his mouth, the ghosts' is radially outward).
    /// The wind lean measures against it.
    pub up: Vec2<Pixels>,
    /// The smoothed travel wind - direction and speed fraction;
    /// sweeps the hair back, scales the sway and lets parked
    /// actors droop.
    pub wind: Vec2<Pixels>,
    /// The strand color.
    pub color: Color<f64>,
    /// The actor's composite alpha (portal fades, house dimming).
    pub alpha: Alpha,
}
