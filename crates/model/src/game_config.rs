//! [`GameConfig`] - the tunable rules and sizes of a run.

use crate::BoardRotate;
use crate::DeadReset;
use crate::GhostCount;
use crate::GhostFlick;
use crate::GhostHold;
use crate::GhostLure;
use crate::GhostPortals;
use crate::Lives;
use crate::ModeCycles;
use crate::PlayerCount;
use crate::RouteDrawing;
use crate::Score;
use crate::SlowMotion;
use crate::TouchPortal;
use crate::TrollHair;
use crate::VsSitOut;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_physics::Speed;
use std::time::Duration;

/// The rules and dimensions of a run - distances as
/// [`Distance<`[`Pixels`]`>`], speeds as [`Speed`].
///
/// Every field has a playable default; a deserialized config fills
/// missing keys from [`GameConfig::default`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GameConfig {
    /// Pacman's travel speed in px/s.
    pub pacman_speed: Speed,
    /// Global pacman speed factor `> 0` - a slower or faster game
    /// keeps its feel.
    pub pacman_speed_factor: Fraction,
    /// The ghosts' hunting speed in px/s.
    pub ghost_speed: Speed,
    /// Global ghost speed factor `> 0`.
    pub ghost_speed_factor: Fraction,
    /// Frightened speed in px/s - slower, eatable ghosts.
    pub frightened_speed: Speed,
    /// Eaten eyes' return speed in px/s - they rush home.
    pub eaten_speed: Speed,
    /// How long an energizer frightens the ghosts.
    pub frightened_duration: Duration,
    /// The tail of the frightened time the ghosts flash their
    /// expiry warning.
    pub frightened_flash: Duration,
    /// How long a scatter leg of the mode schedule runs.
    pub scatter_duration: Duration,
    /// How long a chase leg of the mode schedule runs.
    pub chase_duration: Duration,
    /// How many scatter/chase swaps run before the board stays in
    /// chase for good.
    pub mode_cycles: ModeCycles,
    /// The countdown before actors are released - after a start, a
    /// death and a level clear.
    pub ready_pause: Duration,
    /// How long the death animation runs.
    pub dying_duration: Duration,
    /// How long the level-cleared banner shows before the board
    /// switches.
    pub cleared_pause: Duration,
    /// The lives a run starts with.
    pub lives: Lives,
    /// How many ghosts hunt - `1..=4`, the menu's toggle group.
    pub ghost_count: GhostCount,
    /// Whether the hunters may use the portal edges - off, on or
    /// unlocked by the rising level.
    pub ghost_portals: GhostPortals,
    /// Whether pacman and the ghosts wear the troll hair.
    pub troll_hair: TrollHair,
    /// What pacman's death resets - the ghosts back into the house
    /// (the arcade way), or just pacman onto a fair field spawn
    /// while the hunters keep roaming.
    pub dead_reset: DeadReset,
    /// Whether a finger may pin a ghost in place - the beginner's
    /// grip, holding the hunter until the touch lets go.
    pub ghost_hold: GhostHold,
    /// Whether a held touch drops a decoy pulling the hunters
    /// toward it - one lure per level.
    pub ghost_lure: GhostLure,
    /// Whether a dragged finger lays down a route pacman follows -
    /// off, a touch steers him with the classic pulled string.
    pub route_drawing: RouteDrawing,
    /// Whether two simultaneous touches open a temporary portal
    /// between their spots.
    pub touch_portal: TouchPortal,
    /// Whether two free fingers may twist the board's view - a
    /// purely visual rotation toward one side of the table.
    pub board_rotate: BoardRotate,
    /// Whether a two-finger hold dilates time on the board.
    pub slow_motion: SlowMotion,
    /// Whether a swipe across a ghost flicks it away.
    pub ghost_flick: GhostFlick,
    /// The seats at the table - `1` is the solo run, `2..=5` claims
    /// that many ghosts for human players steering their rim pad.
    pub player_count: PlayerCount,
    /// Whether an eaten player ghost stays benched for the rest of
    /// the level.
    pub vs_sit_out: VsSitOut,
    /// The score awarding an extra life - once per run.
    pub extra_life_at: Score,
    /// The base points of a ghost chain - each frightened ghost
    /// eaten doubles it (200, 400, 800, 1600).
    pub ghost_chain_base: Score,
    /// The points for a dot.
    pub dot_points: Score,
    /// The points for an energizer.
    pub energizer_points: Score,
    /// Free margin in pixels between the surface and the board rim.
    pub field_margin: Distance<Pixels>,
    /// The maze wall stroke as a fraction of the corridor pitch.
    pub wall_fraction: Fraction,
    /// Pacman's body radius as a fraction of the corridor pitch.
    pub pacman_radius_fraction: Fraction,
    /// A ghost's body radius as a fraction of the corridor pitch.
    pub ghost_radius_fraction: Fraction,
}

impl GameConfig {
    /// `pacman_speed` scaled by `pacman_speed_factor`.
    pub fn effective_pacman_speed(&self) -> Speed {
        Speed::new(self.pacman_speed.as_f64() * self.pacman_speed_factor.clamped().as_f64())
    }

    /// `ghost_speed` scaled by `ghost_speed_factor`.
    pub fn effective_ghost_speed(&self) -> Speed {
        Speed::new(self.ghost_speed.as_f64() * self.ghost_speed_factor.clamped().as_f64())
    }
}

impl Default for GameConfig {
    /// A playable default: a brisk pacman, slightly slower ghosts,
    /// six frightened seconds and three lives.
    fn default() -> Self {
        Self {
            pacman_speed: Speed::new(230.0),
            pacman_speed_factor: Fraction::new(1.0),
            ghost_speed: Speed::new(215.0),
            ghost_speed_factor: Fraction::new(1.0),
            frightened_speed: Speed::new(130.0),
            eaten_speed: Speed::new(420.0),
            frightened_duration: Duration::from_millis(6000),
            frightened_flash: Duration::from_millis(1700),
            scatter_duration: Duration::from_millis(7000),
            chase_duration: Duration::from_millis(20000),
            mode_cycles: ModeCycles(4),
            ready_pause: Duration::from_millis(1800),
            dying_duration: Duration::from_millis(1400),
            cleared_pause: Duration::from_millis(5000),
            lives: Lives(3),
            ghost_count: GhostCount(2),
            ghost_portals: GhostPortals::default(),
            troll_hair: TrollHair::default(),
            dead_reset: DeadReset::default(),
            ghost_hold: GhostHold::default(),
            ghost_lure: GhostLure::default(),
            route_drawing: RouteDrawing::default(),
            touch_portal: TouchPortal::default(),
            board_rotate: BoardRotate::default(),
            slow_motion: SlowMotion::default(),
            ghost_flick: GhostFlick::default(),
            player_count: PlayerCount::default(),
            vs_sit_out: VsSitOut::default(),
            extra_life_at: Score(10_000),
            ghost_chain_base: Score(200),
            dot_points: Score(10),
            energizer_points: Score(50),
            field_margin: Distance::new(14.0),
            wall_fraction: Fraction::new(0.16),
            pacman_radius_fraction: Fraction::new(0.36),
            ghost_radius_fraction: Fraction::new(0.24),
        }
    }
}
