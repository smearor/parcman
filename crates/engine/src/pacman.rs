//! [`Pacman`] - the player's body: travel state, steering memory
//! and the mouth animation.

use crate::TravelIntent;
use crate::mover::Mover;
use parcman_model::Arena;
use parcman_model::Fraction;
use parcman_model::Maze;
use parcman_model::NodeId;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use std::collections::VecDeque;
use std::f64::consts::FRAC_PI_3;
use std::time::Duration;

/// How strongly a steer command must oppose the travel direction to
/// trigger a mid-edge reversal.
pub const REVERSE_THRESHOLD: f64 = -0.5;

/// The mouth cycle rate in radians per second of movement.
const MOUTH_RATE: f64 = 9.0;

/// The energized mouth's tempo - the powered chew is a slow,
/// menacing grind at half speed.
const MOUTH_POWER_RATE: f64 = 4.5;

/// The widest the mouth opens - the classic ~60 degree wedge.
pub const MOUTH_MAX: f64 = FRAC_PI_3;

/// The player - where pacman is on the graph, where the player
/// wants him and how far his mouth has opened.
#[derive(Debug, Clone)]
pub struct Pacman {
    /// The position on the maze graph.
    pub mover: Mover,
    /// The direction the player last asked for - kept until a new
    /// steer arrives, like the arcade stick.
    pub desired: Option<Vec2<Pixels>>,
    /// The categorical reading of `desired` - the junction choice
    /// consults this, so a ring course stays a ring course.
    pub intent: Option<TravelIntent>,
    /// The drawn route's waypoints - nodes the finger traced;
    /// consumed head-first at every junction while it lasts.
    /// Overrides `intent` until it runs out or a manual steer
    /// clears it.
    pub route: VecDeque<NodeId>,
    /// The mouth cycle phase - advances while moving.
    pub mouth_phase: RotationRad,
    /// Whether pacman is alive - the death phase animates him out.
    pub alive: bool,
    /// The smoothed travel wind - chases the travel tangent scaled
    /// by the speed fraction; the renderer trails his hair off it.
    pub wind: Vec2<Pixels>,
    /// The smoothed render heading - chases [`heading`](Self::heading)
    /// along the shortest arc so direction changes animate instead
    /// of snapping.
    pub facing: RotationRad,
}

impl Pacman {
    /// Pacman parked on `node`, mouth closed, no steer yet.
    pub fn parked(node: NodeId) -> Self {
        Self {
            mover: Mover::parked(node),
            desired: None,
            intent: None,
            route: VecDeque::new(),
            mouth_phase: RotationRad::ZERO,
            alive: true,
            wind: Vec2::ZERO,
            facing: RotationRad::ZERO,
        }
    }

    /// The pixel position on the board.
    pub fn position(&self, arena: &Arena, maze: &Maze) -> Vec2<Pixels> {
        self.mover.position(arena, maze)
    }

    /// The direction the body faces: the travel tangent while
    /// moving, the last steered heading while parked - right before
    /// the first steer, like the arcade original.
    pub fn heading(&self, arena: &Arena, maze: &Maze) -> RotationRad {
        let direction = if self.mover.at_node() {
            self.desired.unwrap_or(Vec2::new(1.0, 0.0))
        } else {
            self.mover.tangent(arena, maze)
        };
        direction.direction()
    }

    /// The mouth's openness - a sine of the cycle phase.
    pub fn mouth(&self) -> Fraction {
        Fraction::new(self.mouth_phase.as_f64().sin().abs())
    }

    /// Advances the mouth cycle by `dt` while `moving` - parked
    /// pacman keeps his mouth as is, and an energized one chews at
    /// half tempo.
    pub fn animate(&mut self, dt: Duration, powered: bool) {
        if !self.mover.at_node() {
            let rate = if powered { MOUTH_POWER_RATE } else { MOUTH_RATE };
            self.mouth_phase += RotationRad::new(dt.as_secs_f64() * rate);
        }
    }
}
