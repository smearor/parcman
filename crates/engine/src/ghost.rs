//! [`Ghost`] - one hunter: travel state, mode and release timing.

use crate::mover::Mover;
use parcman_model::Arena;
use parcman_model::GhostKind;
use parcman_model::GhostMode;
use parcman_model::Maze;
use parcman_model::NodeId;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;
use std::time::Duration;

/// One ghost - a [`Mover`] plus the mode it currently hunts in.
#[derive(Debug, Clone)]
pub struct Ghost {
    /// Which ghost this is - drives the targeting and the color.
    pub kind: GhostKind,
    /// The position on the maze graph.
    pub mover: Mover,
    /// The behaviour state.
    pub mode: GhostMode,
    /// Whether the ghost has left the house yet - unreleased ghosts
    /// wait inside until their delay runs out.
    pub released: bool,
    /// The remaining wait inside the house before release.
    pub release_left: Duration,
    /// The smoothed travel wind - chases the travel tangent scaled
    /// by the speed fraction; the renderer trails the hair off it.
    pub wind: Vec2<Pixels>,
    /// Whether a finger pins the ghost in place - the beginner's
    /// grip; held ghosts struggle on the spot instead of hunting.
    pub held: bool,
    /// The flick's impulse - direction and remaining time while
    /// the flicked ghost shoots off before regrouping.
    pub flick: Option<(Vec2<Pixels>, Duration)>,
    /// Whether a human owns this ghost's rim pad in the versus
    /// game.
    pub player: bool,
    /// The pad player's forced direction while their finger drags
    /// the rim marker - overrides the AI's target choice.
    pub steer: Option<Vec2<Pixels>>,
    /// The pad puck's current displacement off its rest spot - the
    /// renderer slides the marker with it.
    pub pad: Vec2<Pixels>,
    /// Whether an eaten player ghost sits the level out in the
    /// house - the versus bench rule.
    pub benched: bool,
}

impl Ghost {
    /// A ghost of `kind` parked in the house, released after
    /// `release_left`.
    pub fn in_house(kind: GhostKind, release_left: Duration) -> Self {
        Self {
            kind,
            mover: Mover::parked(NodeId::HOUSE),
            mode: GhostMode::Scatter,
            released: false,
            release_left,
            wind: Vec2::ZERO,
            held: false,
            flick: None,
            player: false,
            steer: None,
            pad: Vec2::ZERO,
            benched: false,
        }
    }

    /// The pixel position on the board.
    pub fn position(&self, arena: &Arena, maze: &Maze) -> Vec2<Pixels> {
        self.mover.position(arena, maze)
    }

    /// Whether the ghost may take house doors - only the waiting,
    /// the leaving and the returning eyes cross it.
    pub fn may_enter_house(&self) -> bool {
        self.mover.node == NodeId::HOUSE || self.mode == GhostMode::Eaten
    }
}
