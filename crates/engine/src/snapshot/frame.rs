//! [`Snapshot`] - the frozen render state of one tick.

use crate::GhostPose;
use crate::PacmanPose;
use crate::snapshot::GhostPad;
use crate::snapshot::PortalEnds;
use parcman_model::Fraction;
use parcman_model::GamePhase;
use parcman_model::Level;
use parcman_model::Lives;
use parcman_model::NodeId;
use parcman_model::Score;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;
use std::time::Duration;

/// Everything a renderer needs for one frame - poses, bookkeeping
/// and the remaining dots as a bitmask. The maze and the arena stay
/// out: they change only on level switches and resizes, so they
/// travel inside the static-layer jobs instead.
#[derive(Debug, Clone)]
pub struct Snapshot {
    /// The current phase.
    pub phase: GamePhase,
    /// Progress through the timed phases (ready, dying, cleared) -
    /// the banners animate off it.
    pub phase_progress: Fraction,
    /// The engine's animation clock - energizers, portals and
    /// frightened flashes pulse off it.
    pub anim: Duration,
    /// Pacman's pose.
    pub pacman: PacmanPose,
    /// The four ghosts' poses, in [`GhostKind`] order.
    ///
    /// [`GhostKind`]: parcman_model::GhostKind
    pub ghosts: Vec<GhostPose>,
    /// The current score.
    pub score: Score,
    /// The best score this session reached.
    pub high: Score,
    /// The lives left.
    pub lives: Lives,
    /// The current level.
    pub level: Level,
    /// The dots still on the board.
    pub dots_left: u32,
    /// The uneaten dots as a bitmask indexed by `DotId::index`.
    pub dot_mask: Vec<u64>,
    /// Which energizer nodes are still armed - indexed like the
    /// maze's energizer list.
    pub energizers: Vec<(NodeId, bool)>,
    /// The intermission's demo pill position - `None` while none
    /// is spawned (or outside the demo).
    pub demo_pill: Option<Vec2<Pixels>>,
    /// The pills the demo pacman ate - the trailing scoreboard
    /// shows it during the intermission.
    pub demo_score: Score,
    /// The drawn route's remaining waypoints in pixels - the
    /// renderer trails the line pacman will still run.
    pub route: Vec<Vec2<Pixels>>,
    /// The live decoy's position - `None` while no lure pulls the
    /// hunters.
    pub lure: Option<Vec2<Pixels>>,
    /// The touch portal's open ends - `None` while none is open.
    pub portal: Option<PortalEnds>,
    /// Whether the two-finger slow motion dilates time this tick.
    pub slowmo: bool,
    /// The versus players' steering pads on the rim - empty in the
    /// solo game.
    pub pads: Vec<GhostPad>,
}
