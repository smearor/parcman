//! [`PacmanPose`] - pacman's drawable state.

use parcman_model::Fraction;
use smearor_commons_color::Alpha;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;

/// Pacman's pose for one frame.
#[derive(Debug, Clone, Copy)]
pub struct PacmanPose {
    /// The center on the board in pixels.
    pub position: Vec2<Pixels>,
    /// The direction the mouth faces.
    pub heading: RotationRad,
    /// The mouth's openness - `0` closed, `1` the full wedge.
    pub mouth: Fraction,
    /// The body radius in pixels.
    pub radius: Distance<Pixels>,
    /// Whether pacman is alive - the death phase fades him out.
    pub alive: bool,
    /// The portal transit fade - opaque everywhere, dips to
    /// transparent at the teleport's midpoint.
    pub alpha: Alpha,
    /// The joy expression's remaining time - set when pacman gulps
    /// a ghost, `0` for his regular look.
    pub joy: Fraction,
    /// The smoothed travel wind - direction plus speed fraction of
    /// the board's top speed; the troll hair trails and sways off
    /// it, and a parked pacman lets it droop.
    pub wind: Vec2<Pixels>,
    /// The energized time left as a fraction of its duration - the
    /// troll hair bleaches as it runs out, `0` unpowered.
    pub power: Fraction,
}
