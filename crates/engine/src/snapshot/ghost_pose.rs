//! [`GhostPose`] - a ghost's drawable state.

use parcman_model::Fraction;
use parcman_model::GhostKind;
use parcman_model::GhostMode;
use smearor_commons_color::Alpha;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use std::time::Duration;

/// A ghost's pose for one frame.
#[derive(Debug, Clone, Copy)]
pub struct GhostPose {
    /// Which ghost this is.
    pub kind: GhostKind,
    /// The center on the board in pixels.
    pub position: Vec2<Pixels>,
    /// The travel direction - the eyes look there.
    pub heading: RotationRad,
    /// The behaviour state.
    pub mode: GhostMode,
    /// The body radius in pixels.
    pub radius: Distance<Pixels>,
    /// The remaining frightened time - the renderer flashes the
    /// warning when it runs low.
    pub frightened_left: Duration,
    /// Whether the ghost still sits in the house - drawn dimmed
    /// through the door.
    pub in_house: bool,
    /// The portal transit fade - opaque everywhere, dips to
    /// transparent at the teleport's midpoint.
    pub alpha: Alpha,
    /// The smoothed travel wind - direction plus speed fraction of
    /// the board's top speed; the troll hair trails and sways off
    /// it, and a parked ghost lets it droop.
    pub wind: Vec2<Pixels>,
    /// The killer's victory-spin progress - `0` for every innocent
    /// ghost; while `Dying` runs, the ghost that caught pacman
    /// counts up so the renderer can stop, blacken, twirl and
    /// recolor it.
    pub spin: Fraction,
    /// Whether a finger pins the ghost - the renderer shakes it.
    pub held: bool,
}
