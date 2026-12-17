//! [`ParcmanEngine`] - the headless game simulation.
//!
//! Owns the circular maze graph, the pixel [`Arena`], pacman and
//! the four ghosts. [`step`](Self::step) advances the world by real
//! elapsed time, runs the phase machine and returns the
//! [`GameEvent`]s it produced. The engine is deterministic: the
//! maze, the frightened ghosts' choices and the release order all
//! derive from the level's [`MazeSpec::seed`].

use crate::EngineError;
use crate::Ghost;
use crate::Pacman;
use crate::TravelIntent;
use crate::lure::Lure;
use crate::mover::Mover;
use crate::pacman::REVERSE_THRESHOLD;
use crate::portal::Portal;
use crate::snapshot::GhostPad;
use crate::snapshot::GhostPose;
use crate::snapshot::PacmanPose;
use crate::snapshot::PortalEnds;
use crate::snapshot::Snapshot;
use crate::state::DemoStage;
use crate::state::DemoState;
use crate::state::Hunt;
use crate::state::PhaseClock;
use crate::state::Pickups;
use crate::state::Run;
use parcman_model::Arena;
use parcman_model::DeadReset;
use parcman_model::DoorCount;
use parcman_model::EdgeId;
use parcman_model::EdgeKind;
use parcman_model::Exit;
use parcman_model::Fraction;
use parcman_model::GameConfig;
use parcman_model::GameEvent;
use parcman_model::GamePhase;
use parcman_model::GhostKind;
use parcman_model::GhostMode;
use parcman_model::Level;
use parcman_model::Lives;
use parcman_model::Maze;
use parcman_model::MazeRng;
use parcman_model::MazeSeed;
use parcman_model::MazeSpec;
use parcman_model::ModeCycles;
use parcman_model::NodeId;
use parcman_model::Score;
use smearor_commons_color::Alpha;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use std::f64::consts::FRAC_PI_2;
use std::f64::consts::FRAC_PI_4;
use std::f64::consts::PI;
use std::f64::consts::TAU;
use std::time::Duration;
use tracing::debug;

/// The largest single step taken - a stalled frame must not tunnel
/// bodies across corridors.
const MAX_STEP: Duration = Duration::from_millis(50);

/// The ghosts' staggered release delays inside the house, in
/// [`GhostKind`] order - Blinky leaves immediately.
const RELEASE_DELAYS: [Duration; 4] = [
    Duration::from_millis(0),
    Duration::from_millis(1200),
    Duration::from_millis(2800),
    Duration::from_millis(4500),
];

/// The touch dead-zone around pacman's center - nearer steer
/// targets are ignored, so a resting finger does not jitter him.
const STEER_DEADZONE: f64 = 0.18;

/// How long `Title`/`GameOver` may idle before the intermission
/// demo takes the stage.
const INTERMISSION_DELAY: Duration = Duration::from_secs(5);

/// How long pacman waits after his demo spawn before the first
/// pill appears.
const DEMO_SPAWN_PAUSE: Duration = Duration::from_millis(500);

/// The hair wind's smoothing time constant in seconds - ~0.2 s
/// gives the troll hair its trailing whip without looking laggy.
const WIND_TAU: f64 = 0.22;

/// Pacman's facing smoothing in seconds - ~0.1 s turns the
/// direction snaps into a quick, readable swivel.
const FACE_TAU: f64 = 0.12;

/// The most route waypoints a drawn path may queue.
const ROUTE_MAX: usize = 48;

/// How long a flicked ghost shoots off before regrouping.
const FLICK_TIME: Duration = Duration::from_millis(700);

/// How long a dropped lure pulls the hunters.
const LURE_TIME: Duration = Duration::from_secs(3);

/// How long a two-finger portal stays open after the last refresh.
const PORTAL_TIME: Duration = Duration::from_secs(6);

/// The slow motion's time factor - the board runs at ~40 % while
/// the two fingers hold.
const SLOWMO_FACTOR: f64 = 0.42;

/// The versus pads' puck radius as a corridor fraction.
const PAD_RADIUS: f64 = 0.34;

/// How far the pad's rim seat sits inside the board's outer edge,
/// as a corridor fraction.
const PAD_SEAT_INSET: f64 = 0.55;

/// The pad's puck travel as a corridor fraction - the stick's
/// rim.
const PAD_TRAVEL: f64 = 0.9;

/// The pad's neutral zone as a puck-radius fraction - a rested
/// puck steers nothing.
const PAD_DEADZONE: f64 = 0.5;

/// The headless parcman simulation.
pub struct ParcmanEngine {
    /// The run's rules and dimensions.
    config: GameConfig,
    /// The surface extent the board is laid out on.
    area: Vec2<Pixels>,
    /// The current level's generated labyrinth.
    maze: Maze,
    /// The board's pixel layout.
    arena: Arena,
    /// Where the run stands - phase, countdowns, anim clock.
    clock: PhaseClock,
    /// The run's bookkeeping - score, record, lives, level.
    run: Run,
    /// The player.
    pacman: Pacman,
    /// The four ghosts, in [`GhostKind`] order.
    ghosts: Vec<Ghost>,
    /// The board's edible content.
    pickups: Pickups,
    /// The hunters' mood - schedule and frightened window.
    hunt: Hunt,
    /// The remaining time of pacman's joy expression - set when he
    /// gulps a ghost, the renderer reads it as a happy face.
    pacman_joy: Duration,
    /// The ghost that caught pacman - set with the `Dying` phase so
    /// it can hold its victory spin, cleared on the next spawn.
    killer: Option<GhostKind>,
    /// The dropped decoy - set by the touch-lure power, pulls the
    /// hunters' chase target while it lasts.
    lure: Option<Lure>,
    /// Whether this level's lure was already spent - one per
    /// level.
    lure_used: bool,
    /// The live touch portal - refreshed while both fingers hold.
    portal: Option<Portal>,
    /// Whether the two-finger slow motion holds right now - the
    /// input side's flag, gated by the config's `slow_motion`.
    slowmo: bool,
    /// The simulation's revision - bump on every visible change.
    generation: u64,
    /// The deterministic generator - frightened ghosts and house
    /// exits draw from it.
    rng: MazeRng,
    /// The intermission attract demo's bookkeeping.
    demo: DemoState,
}

impl ParcmanEngine {
    /// A new engine on `area`: level 1's maze laid out, actors
    /// parked, phase [`GamePhase::Title`].
    pub fn new(config: GameConfig, area: Vec2<Pixels>) -> Result<Self, EngineError> {
        let spec = MazeSpec::for_level(1);
        let maze = Maze::generate(spec);
        let arena = Arena::new(area, &maze.spec(), config.field_margin);
        if arena.corridor().as_f64() < 24.0 {
            return Err(EngineError::AreaTooSmall(area));
        }
        let mut engine = Self {
            config,
            area,
            maze,
            arena,
            clock: PhaseClock::new(),
            run: Run::new(),
            pacman: Pacman::parked(NodeId::HOUSE),
            ghosts: Vec::new(),
            pickups: Pickups::new(0, 0),
            hunt: Hunt::new(),
            pacman_joy: Duration::ZERO,
            killer: None,
            lure: None,
            lure_used: false,
            portal: None,
            slowmo: false,
            generation: 0,
            rng: MazeRng::new(MazeSeed(spec.seed.0 ^ 0x5bd1e995)),
            demo: DemoState::new(),
        };
        engine.spawn_actors();
        Ok(engine)
    }

    /// Re-lays the board on a new surface extent - topology, dots
    /// and travel progress survive untouched.
    pub fn resize(&mut self, area: Vec2<Pixels>) {
        self.area = area;
        self.arena = Arena::new(area, &self.maze.spec(), self.config.field_margin);
        self.generation += 1;
    }

    /// The board's pixel layout.
    pub fn arena(&self) -> &Arena {
        &self.arena
    }

    /// The current labyrinth.
    pub fn maze(&self) -> &Maze {
        &self.maze
    }

    /// The current phase.
    pub fn phase(&self) -> GamePhase {
        self.clock.phase
    }

    /// The simulation's revision - changes on every visible step.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The run's rules.
    pub fn config(&self) -> &GameConfig {
        &self.config
    }

    /// The current score.
    pub fn score(&self) -> Score {
        self.run.score
    }

    /// The best score reached - session and record combined.
    pub fn high(&self) -> Score {
        self.run.high
    }

    /// Pre-seeds the record the session keeps beating - the
    /// persisted all-time high restored at launch.
    pub fn seed_high(&mut self, high: Score) {
        self.run.high = high;
    }

    /// The lives left.
    pub fn lives(&self) -> Lives {
        self.run.lives
    }

    /// The current level.
    pub fn level(&self) -> Level {
        self.run.level
    }

    /// Pacman's body radius in pixels.
    pub fn pacman_radius(&self) -> Distance<Pixels> {
        self.arena.corridor() * self.config.pacman_radius_fraction.clamped().as_f64()
    }

    /// A ghost's body radius in pixels.
    pub fn ghost_radius(&self) -> Distance<Pixels> {
        self.arena.corridor() * self.config.ghost_radius_fraction.clamped().as_f64()
    }

    /// Applies a changed config (menu sliders) - geometry-agnostic
    /// fields take effect immediately.
    pub fn set_config(&mut self, config: GameConfig) {
        // A changed ghost count applies live: extras retire, new
        // hunters queue in the house with their release delay.
        let count = usize::from(config.ghost_count.clamped().0);
        self.ghosts.truncate(count);
        while self.ghosts.len() < count {
            let kind = GhostKind::ALL[self.ghosts.len()];
            self.ghosts.push(Ghost::in_house(kind, RELEASE_DELAYS[kind.index()]));
        }
        let doors_changed = config.ghost_count != self.config.ghost_count;
        self.config = config;
        if doors_changed {
            // The door count is baked into the maze - regenerate
            // the same seed and carry the eaten dots over; their
            // ids are stable because only the house edges differ.
            let eaten = self.pickups.dots_eaten.clone();
            self.build_level();
            for (index, flag) in self.pickups.dots_eaten.iter_mut().enumerate() {
                *flag = eaten.get(index).copied().unwrap_or(false);
            }
            self.pickups.dots_left = self.pickups.dots_eaten.iter().filter(|flag| !**flag).count() as u32;
        }
        self.sync_players();
        self.generation += 1;
    }

    /// Applies `f` to the config and re-applies it - the menu's
    /// `config.ghost_count = n` shorthand.
    pub fn update_config(&mut self, f: impl FnOnce(&mut GameConfig)) {
        let mut config = self.config().clone();
        f(&mut config);
        self.set_config(config);
    }

    /// A press on the board - starts the run from `Title`,
    /// `GameOver` and the `Intermission` demo, ignored while the
    /// game is live.
    pub fn press(&mut self) -> Vec<GameEvent> {
        match self.clock.phase {
            GamePhase::Title | GamePhase::GameOver | GamePhase::Intermission => self.start_run(),
            _ => Vec::new(),
        }
    }

    /// Restarts the run from any phase - the menu card's new-game
    /// button, deliberately different from [`press`](Self::press).
    pub fn restart(&mut self) -> Vec<GameEvent> {
        self.start_run()
    }

    /// Points pacman's nose at `direction` - the arcade stick: kept
    /// until the next steer. The categorical intent is derived now,
    /// so a ring course stays a ring course on every junction. A
    /// manual steer abandons a drawn route.
    pub fn steer(&mut self, direction: Vec2<Pixels>) {
        let magnitude = direction.magnitude_f64();
        if magnitude > 1e-3 {
            let direction = direction / magnitude;
            self.pacman.desired = Some(direction);
            self.pacman.route.clear();
            let position = self.pacman.position(&self.arena, &self.maze);
            self.pacman.intent = Some(TravelIntent::of(direction, position, self.arena.center()));
        }
    }

    /// Extends the drawn route toward `point` - the finger's trace
    /// snapped onto the nearest node, deduplicated so stalling the
    /// pen does not queue the same junction twice. A route's first
    /// waypoint is only queued once pacman has somewhere to go.
    pub fn route_to(&mut self, point: Vec2<Pixels>) {
        if !self.config.route_drawing.enabled() {
            return;
        }
        let node = self.arena.nearest_node(&self.maze, point);
        if self.maze.node(node).ring.is_house() || self.pacman.route.back() == Some(&node) || self.pacman.route.len() >= ROUTE_MAX {
            return;
        }
        if self.pacman.route.is_empty() && node == self.pacman_node() {
            return;
        }
        self.pacman.route.push_back(node);
    }

    /// Abandons the drawn route - the last steer (or the junction
    /// fallback) takes over again, like a manual steer does.
    pub fn clear_route(&mut self) {
        self.pacman.route.clear();
    }

    /// The ghost under `point` - the touch powers' hit test: any
    /// live-bodied hunter within a generous radius of its body.
    /// Bare eyes hurrying home cannot be grabbed.
    pub fn ghost_at(&self, point: Vec2<Pixels>) -> Option<GhostKind> {
        let reach = self.ghost_radius().as_f64() * 1.4;
        self.ghosts
            .iter()
            .filter(|ghost| ghost.released && ghost.mode != GhostMode::Eaten)
            .filter(|ghost| ghost.position(&self.arena, &self.maze).distance_f64(&point) < reach)
            .min_by(|a, b| {
                a.position(&self.arena, &self.maze)
                    .distance_f64(&point)
                    .partial_cmp(&b.position(&self.arena, &self.maze).distance_f64(&point))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|ghost| ghost.kind)
    }

    /// A finger pins `kind` in place (or lets go) - the touch-hold
    /// power; ignored while the power is off.
    pub fn hold_ghost(&mut self, kind: GhostKind, held: bool) {
        if !self.config.ghost_hold.enabled() {
            return;
        }
        if let Some(ghost) = self.ghosts.iter_mut().find(|ghost| ghost.kind == kind) {
            ghost.held = held;
        }
    }

    /// Flicks `kind` along `direction` - the ghost shoots off at
    /// top speed for a moment before regrouping. Ignored while the
    /// flick power is off.
    pub fn flick_ghost(&mut self, kind: GhostKind, direction: Vec2<Pixels>) {
        if !self.config.ghost_flick.enabled() || direction.magnitude_f64() < 1e-3 {
            return;
        }
        if let Some(ghost) = self.ghosts.iter_mut().find(|ghost| ghost.kind == kind && ghost.mode != GhostMode::Eaten) {
            ghost.held = false;
            ghost.flick = Some((direction / direction.magnitude_f64(), FLICK_TIME));
        }
    }

    /// Drops the level's decoy at `point` - the hunters chase the
    /// lure instead of pacman for a moment. One per level, ignored
    /// while the lure power is off.
    pub fn drop_lure(&mut self, point: Vec2<Pixels>) {
        if !self.config.ghost_lure.enabled() || self.lure_used {
            return;
        }
        let node = self.arena.nearest_node(&self.maze, point);
        if self.maze.node(node).ring.is_house() {
            return;
        }
        self.lure = Some(Lure { node, left: LURE_TIME });
        self.lure_used = true;
    }

    /// Opens (or refreshes) the touch portal between the two spots
    /// nearest `a` and `b` - pacman stepping onto one end pops out
    /// the other while the portal lives.
    pub fn set_portal(&mut self, a: Vec2<Pixels>, b: Vec2<Pixels>) {
        if !self.config.touch_portal.enabled() {
            return;
        }
        let a = self.arena.nearest_node(&self.maze, a);
        let b = self.arena.nearest_node(&self.maze, b);
        if a == b || self.maze.node(a).ring.is_house() || self.maze.node(b).ring.is_house() {
            return;
        }
        self.portal = Some(Portal { a, b, left: PORTAL_TIME });
    }

    /// Twists the board's view by `delta` - the two-finger rotate's
    /// purely visual offset; ignored while the power is off.
    pub fn spin_board(&mut self, delta: RotationRad) {
        if self.config.board_rotate.enabled() {
            self.arena.spin_by(delta);
        }
    }

    /// The two-finger hold's flag - `step` dilates time while it is
    /// set and the slow-motion power is on.
    pub fn set_slowmo(&mut self, held: bool) {
        self.slowmo = held;
    }

    /// The versus pad's puck radius.
    fn pad_radius(&self) -> Distance<Pixels> {
        self.arena.corridor() * PAD_RADIUS
    }

    /// A versus pad's rest spot - radial on the rim, the four
    /// seats on the diagonals, turning with the board's view spin.
    fn pad_center(&self, kind: GhostKind) -> Vec2<Pixels> {
        let seat = RotationRad::new(FRAC_PI_4 + kind.index() as f64 * FRAC_PI_2) + self.arena.spin();
        let rim = self.arena.radius().as_f64() - self.arena.corridor().as_f64() * PAD_SEAT_INSET;
        self.arena.center() + Vec2::from_polar(rim, seat)
    }

    /// The versus pad under `point` - a player ghost's rim marker
    /// while it may steer.
    pub fn pad_at(&self, point: Vec2<Pixels>) -> Option<GhostKind> {
        let reach = self.pad_radius().as_f64() * 1.4;
        self.ghosts
            .iter()
            .filter(|ghost| ghost.player && !ghost.benched)
            .map(|ghost| ghost.kind)
            .find(|kind| self.pad_center(*kind).distance_f64(&point) < reach)
    }

    /// A versus finger drags `kind`'s pad puck: the displacement
    /// forces the ghost's direction - rested inside the deadzone
    /// the AI takes the wheel again.
    pub fn pad_drag(&mut self, kind: GhostKind, point: Vec2<Pixels>) {
        let travel = self.arena.corridor().as_f64() * PAD_TRAVEL;
        let deadzone = self.pad_radius().as_f64() * PAD_DEADZONE;
        let center = self.pad_center(kind);
        if let Some(ghost) = self.ghosts.iter_mut().find(|ghost| ghost.kind == kind && ghost.player) {
            let delta = point - center;
            let len = delta.magnitude_f64();
            ghost.pad = if len > travel { delta * (travel / len) } else { delta };
            ghost.steer = if len > deadzone { Some(delta / len) } else { None };
        }
    }

    /// A versus finger lets `kind`'s pad go - the puck homes and
    /// the AI steers again.
    pub fn pad_release(&mut self, kind: GhostKind) {
        if let Some(ghost) = self.ghosts.iter_mut().find(|ghost| ghost.kind == kind) {
            ghost.pad = Vec2::ZERO;
            ghost.steer = None;
        }
    }

    /// Re-marks the versus seats after a config or spawn change -
    /// `player_count - 1` ghosts in [`GhostKind`] order belong to a
    /// human.
    fn sync_players(&mut self) {
        let seats = usize::from(self.config.player_count.clamped().0.saturating_sub(1));
        for ghost in self.ghosts.iter_mut() {
            ghost.player = ghost.kind.index() < seats;
            if !ghost.player {
                ghost.steer = None;
                ghost.pad = Vec2::ZERO;
                ghost.benched = false;
            }
        }
    }

    /// Steers pacman towards a board point - the touch gesture: the
    /// finger leads, the corridors follow.
    pub fn steer_toward(&mut self, point: Vec2<Pixels>) {
        let delta = point - self.pacman.position(&self.arena, &self.maze);
        if delta.magnitude_f64() > self.arena.corridor().as_f64() * STEER_DEADZONE {
            self.steer(delta);
        }
    }

    /// Advances the simulation by `dt` (clamped to [`MAX_STEP`]) and
    /// drains the produced events. While the configured slow motion
    /// holds, `dt` dilates - clocks, movement and animations all
    /// slow together.
    pub fn step(&mut self, dt: Duration) -> Vec<GameEvent> {
        let mut dt = dt.min(MAX_STEP);
        if self.slowmo && self.config.slow_motion.enabled() && self.clock.phase == GamePhase::Playing {
            dt = dt.mul_f64(SLOWMO_FACTOR);
        }
        self.clock.elapsed += dt;
        self.generation += 1;
        let mut events = Vec::new();
        match self.clock.phase {
            // Title holds until a press starts the run; game over's
            // idle clock hands the stage to the intermission demo
            // after five quiet seconds.
            GamePhase::Title => {}
            GamePhase::GameOver => {
                self.demo.idle += dt;
                if self.demo.idle >= INTERMISSION_DELAY {
                    self.start_intermission();
                }
            }
            GamePhase::Intermission => self.intermission(dt),
            GamePhase::Ready => {
                if self.countdown(dt) {
                    self.clock.phase = GamePhase::Playing;
                }
            }
            GamePhase::Dying => {
                // The field reset lets the hunters roam through the
                // death scene - only the killer holds his victory
                // spin.
                if self.config.dead_reset == DeadReset::Field {
                    let blinky_pos = self.ghosts[GhostKind::Blinky.index()].position(&self.arena, &self.maze);
                    for index in 0..self.ghosts.len() {
                        if self.killer == Some(self.ghosts[index].kind) {
                            continue;
                        }
                        let mut ghost = std::mem::replace(&mut self.ghosts[index], Ghost::in_house(GhostKind::Blinky, Duration::ZERO));
                        self.move_ghost(&mut ghost, dt, blinky_pos);
                        self.ghosts[index] = ghost;
                    }
                }
                if self.countdown(dt) {
                    if self.run.lives.alive() {
                        match self.config.dead_reset {
                            DeadReset::Field => self.respawn_pacman(),
                            DeadReset::House => self.spawn_actors(),
                        }
                        self.enter(GamePhase::Ready, self.config.ready_pause);
                        events.push(GameEvent::Readied);
                    } else {
                        self.clock.phase = GamePhase::GameOver;
                        events.push(GameEvent::GameOver { score: self.run.score });
                    }
                }
            }
            GamePhase::Cleared => {
                if self.countdown(dt) {
                    self.next_level();
                    self.enter(GamePhase::Ready, self.config.ready_pause);
                    events.push(GameEvent::Readied);
                }
            }
            GamePhase::Playing => self.play(dt, &mut events),
        }
        self.breeze(dt);
        events
    }

    /// The frozen render state of this tick.
    pub fn snapshot(&self) -> Snapshot {
        let phase_progress = Fraction::new(1.0 - self.clock.left.as_secs_f64() / self.clock.total.as_secs_f64().max(f64::EPSILON));
        // The killer's spin rides the dying phase's clock.
        let spin = if self.clock.phase == GamePhase::Dying {
            phase_progress
        } else {
            Fraction::ZERO
        };
        let ghosts = self
            .ghosts
            .iter()
            .map(|ghost| GhostPose {
                kind: ghost.kind,
                position: ghost.position(&self.arena, &self.maze),
                heading: ghost.mover.tangent(&self.arena, &self.maze).direction(),
                mode: self.effective_mode(ghost),
                radius: self.ghost_radius(),
                frightened_left: self.hunt.frightened,
                in_house: !ghost.released && ghost.mode != GhostMode::Eaten,
                alpha: self.portal_alpha(&ghost.mover),
                wind: ghost.wind,
                spin: if self.killer == Some(ghost.kind) { spin } else { Fraction::ZERO },
                held: ghost.held,
            })
            .collect();
        // The uneaten dots as a bitmask - the renderer folds them
        // into a single path.
        let mut dot_mask = vec![0u64; self.pickups.dots_eaten.len().div_ceil(64)];
        for (index, eaten) in self.pickups.dots_eaten.iter().enumerate() {
            if !eaten {
                dot_mask[index / 64] |= 1u64 << (index % 64);
            }
        }
        Snapshot {
            phase: self.clock.phase,
            phase_progress,
            anim: self.clock.elapsed,
            pacman: PacmanPose {
                position: self.pacman.position(&self.arena, &self.maze),
                heading: self.pacman.facing,
                mouth: self.pacman.mouth(),
                radius: self.pacman_radius(),
                alive: self.pacman.alive,
                alpha: self.portal_alpha(&self.pacman.mover),
                joy: Fraction::new((self.pacman_joy.as_secs_f64() / 0.9).clamp(0.0, 1.0)),
                wind: self.pacman.wind,
                power: Fraction::new(
                    (self.hunt.frightened.as_secs_f64() / self.config.frightened_duration.mul_f64(self.level_fright_factor()).as_secs_f64()).clamp(0.0, 1.0),
                ),
            },
            ghosts,
            score: self.run.score,
            high: self.run.high,
            lives: self.run.lives,
            level: self.run.level,
            dots_left: self.pickups.dots_left,
            dot_mask,
            energizers: self
                .maze
                .energizers()
                .iter()
                .enumerate()
                .map(|(index, &node)| (node, !self.pickups.energizers_eaten.get(index).copied().unwrap_or(true)))
                .collect(),
            demo_pill: self.demo.pill.map(|node| self.arena.node_position(self.maze.node(node))),
            demo_score: self.demo.score,
            route: self.pacman.route.iter().map(|node| self.arena.node_position(self.maze.node(*node))).collect(),
            lure: self.lure.map(|lure| self.arena.node_position(self.maze.node(lure.node))),
            portal: self.portal.map(|portal| PortalEnds {
                a: self.arena.node_position(self.maze.node(portal.a)),
                b: self.arena.node_position(self.maze.node(portal.b)),
            }),
            slowmo: self.slowmo && self.config.slow_motion.enabled() && self.clock.phase == GamePhase::Playing,
            pads: self
                .ghosts
                .iter()
                .filter(|ghost| ghost.player)
                .map(|ghost| GhostPad {
                    kind: ghost.kind,
                    center: self.pad_center(ghost.kind),
                    offset: ghost.pad,
                    radius: self.pad_radius(),
                    active: !ghost.benched && ghost.mode != GhostMode::Eaten,
                })
                .collect(),
        }
    }

    /// The portal transit fade - dips to transparent at the
    /// teleport's midpoint, opaque on every other edge.
    fn portal_alpha(&self, mover: &Mover) -> Alpha {
        match mover.edge {
            Some(edge) if self.maze.edge(edge).kind == EdgeKind::Portal => Alpha::new((mover.progress.as_f64() - 0.5).abs() * 2.0),
            _ => Alpha::OPAQUE,
        }
    }

    /// A fresh run: score, lives, level 1's maze and parked actors.
    /// `spawn_actors` keeps the board's current layout.
    fn start_run(&mut self) -> Vec<GameEvent> {
        self.demo.idle = Duration::ZERO;
        self.demo.pill = None;
        self.run.level = Level::ONE;
        self.run.score = Score::ZERO;
        self.run.lives = self.config.lives;
        self.run.extra_life_given = false;
        self.build_level();
        self.spawn_actors();
        self.enter(GamePhase::Ready, self.config.ready_pause);
        vec![GameEvent::RunRestarted, GameEvent::Readied]
    }

    /// The next level's maze - same shape rules, new seed; every
    /// benched versus player is back in the game.
    fn next_level(&mut self) {
        self.run.level = self.run.level.next();
        self.build_level();
        self.spawn_actors();
        for ghost in self.ghosts.iter_mut() {
            ghost.benched = false;
        }
    }

    /// Regenerates the board for the current level and re-deals the
    /// dots and energizers.
    fn build_level(&mut self) {
        let mut spec = MazeSpec::for_level(self.run.level.0);
        // The house gets at most as many doors as there are hunters.
        spec.doors = DoorCount(self.config.ghost_count.clamped().0);
        self.maze = Maze::generate(spec);
        self.arena = Arena::new(self.area, &spec, self.config.field_margin);
        self.pickups.dots_eaten = vec![false; self.maze.dots().len()];
        self.pickups.dots_left = self.maze.dots().len() as u32;
        self.pickups.energizers_eaten = vec![false; self.maze.energizers().len()];
        self.rng = MazeRng::new(MazeSeed(spec.seed.0 ^ 0x5bd1e995));
        self.hunt.scatter = true;
        self.hunt.left = self.config.scatter_duration;
        self.hunt.cycle = ModeCycles::default();
        self.hunt.frightened = Duration::ZERO;
        self.hunt.chain = 1;
        // A fresh board re-arms the one-per-level powers.
        self.lure = None;
        self.lure_used = false;
        self.portal = None;
    }

    /// Parks pacman on his spawn and the ghosts in the house with
    /// their staggered release delays. Benched versus players keep
    /// their bench - only a level change frees them.
    fn spawn_actors(&mut self) {
        self.place_pacman(self.maze.pacman_spawn());
        self.pacman_joy = Duration::ZERO;
        self.killer = None;
        let benched: Vec<GhostKind> = self.ghosts.iter().filter(|ghost| ghost.benched).map(|ghost| ghost.kind).collect();
        let count = usize::from(self.config.ghost_count.clamped().0);
        self.ghosts = GhostKind::ALL
            .iter()
            .take(count)
            .map(|kind| Ghost::in_house(*kind, RELEASE_DELAYS[kind.index()]))
            .collect();
        for ghost in self.ghosts.iter_mut() {
            ghost.benched = benched.contains(&ghost.kind);
        }
        self.sync_players();
    }

    /// Pacman's placement on `spawn`: parked, pre-steered along the
    /// ring's tangent so the first press already runs him, render
    /// facing initialized.
    fn place_pacman(&mut self, spawn: NodeId) {
        self.pacman = Pacman::parked(spawn);
        self.pacman.desired = self
            .maze
            .exits(spawn, true, true)
            .find(|exit| self.maze.edge(exit.edge).kind == EdgeKind::Arc)
            .or_else(|| self.maze.exits(spawn, true, true).next())
            .map(|exit| self.arena.edge_tangent(&self.maze, exit.edge, Fraction::ZERO, exit.to));
        // The spawn steer is an orbit - derive the same intent so
        // the first press already runs him ring-true.
        if let Some(desired) = self.pacman.desired {
            self.pacman.intent = Some(TravelIntent::of(desired, self.arena.node_position(self.maze.node(spawn)), self.arena.center()));
        }
        self.pacman.facing = self.pacman.heading(&self.arena, &self.maze);
    }

    /// The field reset's respawn: pacman re-enters on the board's
    /// fairest node while the ghosts keep their ground.
    fn respawn_pacman(&mut self) {
        self.pacman_joy = Duration::ZERO;
        self.killer = None;
        self.place_pacman(self.fair_spawn());
    }

    /// The fairest spawn on the field - the node maximizing the
    /// smallest pixel distance to any ghost, so no hunter camps the
    /// re-entry.
    fn fair_spawn(&self) -> NodeId {
        self.maze
            .nodes()
            .iter()
            .filter(|node| !node.ring.is_house())
            .map(|node| {
                let position = self.arena.node_position(*node);
                let clearance = self
                    .ghosts
                    .iter()
                    .map(|ghost| ghost.position(&self.arena, &self.maze).distance_f64(&position))
                    .fold(f64::INFINITY, f64::min);
                (node.id, clearance)
            })
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(id, _)| id)
            .unwrap_or_else(|| self.maze.pacman_spawn())
    }

    /// Enters a timed phase.
    fn enter(&mut self, phase: GamePhase, duration: Duration) {
        self.clock.phase = phase;
        self.clock.left = duration;
        self.clock.total = duration.max(Duration::from_millis(1));
    }

    /// Counts the phase timer down - `true` when it expires.
    fn countdown(&mut self, dt: Duration) -> bool {
        self.clock.left = self.clock.left.saturating_sub(dt);
        self.clock.left.is_zero()
    }

    /// The live-play step: clocks, movement, eating, collisions.
    fn play(&mut self, dt: Duration, events: &mut Vec<GameEvent>) {
        // The scatter/chase schedule and the frightened timer.
        if self.hunt.cycle < self.config.mode_cycles {
            self.hunt.left = self.hunt.left.saturating_sub(dt);
            if self.hunt.left.is_zero() {
                self.hunt.scatter = !self.hunt.scatter;
                if self.hunt.scatter {
                    self.hunt.cycle.0 += 1;
                }
                self.hunt.left = if self.hunt.scatter {
                    self.config.scatter_duration
                } else {
                    self.config.chase_duration
                };
            }
        }
        self.pacman_joy = self.pacman_joy.saturating_sub(dt);
        // The touch powers' clocks: decoy and portal wind down.
        if let Some(mut lure) = self.lure {
            lure.left = lure.left.saturating_sub(dt);
            self.lure = if lure.left.is_zero() { None } else { Some(lure) };
        }
        if let Some(mut portal) = self.portal {
            portal.left = portal.left.saturating_sub(dt);
            self.portal = if portal.left.is_zero() { None } else { Some(portal) };
        }
        if !self.hunt.frightened.is_zero() {
            self.hunt.frightened = self.hunt.frightened.saturating_sub(dt);
            if self.hunt.frightened.is_zero() {
                self.hunt.chain = 1;
                let mode = self.global_mode();
                for ghost in &mut self.ghosts {
                    if ghost.mode == GhostMode::Frightened {
                        ghost.mode = mode;
                    }
                }
            }
        }
        self.move_pacman(dt);
        let blinky_pos = self.ghosts[GhostKind::Blinky.index()].position(&self.arena, &self.maze);
        for index in 0..self.ghosts.len() {
            // Move the ghost out: the helpers borrow the engine, so
            // a placeholder holds its slot meanwhile.
            let mut ghost = std::mem::replace(&mut self.ghosts[index], Ghost::in_house(GhostKind::Blinky, Duration::ZERO));
            self.move_ghost(&mut ghost, dt, blinky_pos);
            self.ghosts[index] = ghost;
        }
        self.eat(events);
        self.collide(events);
        if self.clock.phase == GamePhase::Playing && self.pickups.dots_left == 0 {
            events.push(GameEvent::LevelCleared { level: self.run.level.next() });
            self.enter(GamePhase::Cleared, self.config.cleared_pause);
        }
        if self.run.score >= self.config.extra_life_at && !self.run.extra_life_given {
            self.run.extra_life_given = true;
            self.run.lives.gain();
            events.push(GameEvent::ExtraLife { lives: self.run.lives });
        }
        self.run.high = self.run.high.max(self.run.score);
    }

    /// The intermission's entry: the sweep begins - dots vanish one
    /// by one until the stage is bare.
    fn start_intermission(&mut self) {
        self.clock.phase = GamePhase::Intermission;
        self.demo.idle = Duration::ZERO;
        self.demo.stage = DemoStage::Sweep;
        self.demo.left = Duration::ZERO;
        // One random dot per interval - paced so a full board
        // clears in about five seconds.
        self.demo.sweep = Duration::from_secs_f64((5.0 / f64::from(self.pickups.dots_left.max(1))).clamp(0.02, 0.08));
        self.demo.pill = None;
        self.demo.score = Score::ZERO;
        debug!("intermission starts");
    }

    /// The attract demo's tick: sweep the dots, park pacman, then
    /// let him chase pill after pill while the ghosts dodge him.
    fn intermission(&mut self, dt: Duration) {
        self.pacman_joy = self.pacman_joy.saturating_sub(dt);
        match self.demo.stage {
            DemoStage::Sweep => {
                self.demo.left = self.demo.left.saturating_sub(dt);
                if !self.demo.left.is_zero() {
                    return;
                }
                self.demo.left = self.demo.sweep;
                let remaining: Vec<usize> = (0..self.pickups.dots_eaten.len()).filter(|&index| !self.pickups.dots_eaten[index]).collect();
                if let Some(&index) = remaining.get(self.rng.below(remaining.len())) {
                    self.pickups.dots_eaten[index] = true;
                    self.pickups.dots_left -= 1;
                }
                if self.pickups.dots_left == 0 {
                    // The stage is bare: pacman appears at a random
                    // junction, the hunters respawn in their house.
                    self.spawn_actors();
                    let spawn = NodeId(1 + self.rng.below(self.maze.junction_count()) as u32);
                    self.pacman = Pacman::parked(spawn);
                    self.demo.stage = DemoStage::Wait;
                    self.demo.left = DEMO_SPAWN_PAUSE;
                }
            }
            DemoStage::Wait | DemoStage::Hunt => {
                // The respawned hunters stream out and keep their
                // distance - pacman gets the right of way.
                let blinky_pos = self.ghosts[GhostKind::Blinky.index()].position(&self.arena, &self.maze);
                for index in 0..self.ghosts.len() {
                    let mut ghost = std::mem::replace(&mut self.ghosts[index], Ghost::in_house(GhostKind::Blinky, Duration::ZERO));
                    self.move_ghost(&mut ghost, dt, blinky_pos);
                    self.ghosts[index] = ghost;
                }
                match self.demo.stage {
                    DemoStage::Wait => {
                        self.demo.left = self.demo.left.saturating_sub(dt);
                        if self.demo.left.is_zero() {
                            self.spawn_demo_pill();
                            self.demo.stage = DemoStage::Hunt;
                        }
                    }
                    DemoStage::Hunt => {
                        self.demo_pacman_step(dt);
                        if let Some(pill) = self.demo.pill {
                            let at = self.arena.node_position(self.maze.node(pill));
                            let reach = self.pacman_radius().as_f64() * 0.8;
                            if self.pacman.position(&self.arena, &self.maze).distance_f64(&at) < reach {
                                self.demo.pill = None;
                                self.demo.score.add(Score(1));
                                self.pacman_joy = Duration::from_millis(900);
                                // A short pause, then the next pill
                                // appears somewhere else.
                                self.demo.stage = DemoStage::Wait;
                                self.demo.left = Duration::from_millis(400 + self.rng.below(500) as u64);
                            }
                        }
                    }
                    DemoStage::Sweep => {}
                }
            }
        }
    }

    /// Places the demo pill on a random junction away from pacman.
    fn spawn_demo_pill(&mut self) {
        let mut node = NodeId(1 + self.rng.below(self.maze.junction_count()) as u32);
        if node == self.pacman_node() {
            node = NodeId(1 + self.rng.below(self.maze.junction_count()) as u32);
        }
        self.demo.pill = Some(node);
    }

    /// The exit toward `target` from `node` - the BFS's first hop
    /// mapped onto the node's corridors; `exclude` keeps the
    /// no-reverse rule when another way exists.
    fn demo_exit(&self, node: NodeId, target: NodeId, exclude: Option<EdgeId>) -> Option<Exit> {
        let mut exits: Vec<Exit> = self.maze.exits(node, true, true).collect();
        if exits.len() > 1
            && let Some(exclude) = exclude
        {
            exits.retain(|exit| exit.edge != exclude);
        }
        let hop = self.maze.bfs_next(node, target, true, true)?;
        exits.iter().find(|exit| exit.to == hop).copied().or_else(|| exits.first().copied())
    }

    /// The demo pacman's step: depart toward the pill, hop to hop;
    /// a bare board parks him at the next junction.
    fn demo_pacman_step(&mut self, dt: Duration) {
        let speed = self.config.effective_pacman_speed().as_f64();
        if self.pacman.mover.at_node()
            && let Some(pill) = self.demo.pill
            && let Some(exit) = self.demo_exit(self.pacman.mover.node, pill, None)
        {
            self.pacman.mover = Mover::depart(self.pacman.mover.node, exit.edge, exit.to);
        }
        let arrived = self.pacman.mover.advance(&self.maze, &self.arena, speed * dt.as_secs_f64());
        if let Some(node) = arrived {
            self.pacman.mover = match self.demo.pill.and_then(|pill| self.demo_exit(node, pill, self.pacman.mover.arrived_via)) {
                Some(exit) => Mover::depart(node, exit.edge, exit.to),
                // No pill on the board - pacman stops and waits.
                None => Mover::parked(node),
            };
        }
        self.pacman.animate(dt, !self.hunt.frightened.is_zero());
    }

    /// The schedule's mode for ghosts that are neither frightened
    /// nor eaten.
    fn global_mode(&self) -> GhostMode {
        if self.hunt.scatter { GhostMode::Scatter } else { GhostMode::Chase }
    }

    /// Whether the hunters may use the portal edges this level -
    /// the config's policy resolved against `self.run.level`.
    fn ghost_portals(&self) -> bool {
        self.config.ghost_portals.allowed_at(self.run.level.0)
    }

    /// The level's hunting speed - level 1 hunts at base speed,
    /// each level adds 6%, capped at 160%.
    fn level_ghost_factor(&self) -> f64 {
        (1.0 + 0.06 * f64::from(self.run.level.0.saturating_sub(1))).min(1.6)
    }

    /// The level's frightened window - level 1 gives the full
    /// duration, it shrinks 10% per level, floored at 50%.
    fn level_fright_factor(&self) -> f64 {
        (1.0 - 0.1 * f64::from(self.run.level.0.saturating_sub(1))).max(0.5)
    }

    /// The node pacman currently counts as - parked bodies their
    /// node, travelling ones the node they run towards. The ghosts'
    /// targeting and the demo's routing both think in nodes.
    fn pacman_node(&self) -> NodeId {
        if self.pacman.mover.at_node() {
            self.pacman.mover.node
        } else {
            self.pacman.mover.toward
        }
    }

    /// What a ghost effectively does - eaten eyes always return
    /// home, an active fright overrides the schedule, everything
    /// else follows the global scatter/chase clock.
    fn effective_mode(&self, ghost: &Ghost) -> GhostMode {
        match ghost.mode {
            GhostMode::Eaten => GhostMode::Eaten,
            GhostMode::Frightened if self.hunt.frightened > Duration::ZERO => GhostMode::Frightened,
            _ => self.global_mode(),
        }
    }

    /// The best-aligned open exit of `node` for `desired` -
    /// `exclude` skips an edge (the arrival corridor, for the
    /// no-reverse rule) unless it is the only way out. Exits worse
    /// than `min_alignment` are not taken.
    fn best_exit(&self, node: NodeId, desired: Vec2<Pixels>, exclude: Option<EdgeId>, pacman: bool, min_alignment: f64) -> Option<Exit> {
        let mut exits: Vec<Exit> = self.maze.exits(node, pacman, pacman || self.ghost_portals()).collect();
        if exits.len() > 1
            && let Some(exclude) = exclude
        {
            exits.retain(|exit| exit.edge != exclude);
        }
        exits
            .into_iter()
            .map(|exit| (self.arena.edge_tangent(&self.maze, exit.edge, Fraction::ZERO, exit.to).dot::<f64>(&desired), exit))
            .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
            .filter(|(alignment, _)| *alignment > min_alignment)
            .map(|(_, exit)| exit)
    }

    /// Pacman's step: departures, reversals, node arrivals.
    fn move_pacman(&mut self, dt: Duration) {
        let speed = self.config.effective_pacman_speed().as_f64();
        // A parked pacman departs on the best-matching corridor once
        // a steer exists - the drawn route outranks it, and the
        // generous alignment keeps him running on a touch board
        // rather than stalling against a wall.
        if self.pacman.mover.at_node() {
            let node = self.pacman.mover.node;
            // The route owns the departure while it has waypoints -
            // a dry queue falls back to the last steer.
            let routed = !self.pacman.route.is_empty() && self.route_step(node);
            if !routed
                && let Some(desired) = self.pacman.desired
                && let Some(exit) = self.best_exit(node, desired, None, true, -0.5)
            {
                self.pacman.mover = Mover::depart(node, exit.edge, exit.to);
            }
        }
        // Mid-edge: a strong reverse steer turns him on the spot -
        // but not while a drawn route owns the steering, or its
        // back-tracking waypoints would ping-pong him on one node.
        if !self.pacman.mover.at_node()
            && self.pacman.route.is_empty()
            && let Some(desired) = self.pacman.desired
            && self.pacman.mover.tangent(&self.arena, &self.maze).dot::<f64>(&desired) < REVERSE_THRESHOLD
        {
            self.pacman.mover.reverse();
        }
        let heading = self.pacman.mover.tangent(&self.arena, &self.maze);
        let arrived = self.pacman.mover.advance(&self.maze, &self.arena, speed * dt.as_secs_f64());
        if let Some(node) = arrived {
            // A live touch portal folds the graph: stepping onto
            // one end pops pacman out the other.
            let node = self.portal.and_then(|portal| portal.other(node)).unwrap_or(node);
            if !self.route_step(node) {
                // Junction choice: the categorical intent re-derives
                // its direction at this junction - an orbit keeps
                // orbiting, a stale world vector cannot drift pacman
                // off his ring. Arrival edges are fair game: a
                // deliberate steer back U-turns him. Fallback:
                // straight on, else park.
                let node_position = self.arena.node_position(self.maze.node(node));
                let desired = self
                    .pacman
                    .intent
                    .map(|intent| intent.direction_at(node_position, self.arena.center()))
                    .unwrap_or(heading);
                self.pacman.mover = match self
                    .best_exit(node, desired, None, true, 0.15)
                    .or_else(|| self.best_exit(node, heading, self.pacman.mover.arrived_via, true, 0.15))
                {
                    Some(exit) => Mover::depart(node, exit.edge, exit.to),
                    None => Mover::parked(node),
                };
            }
        }
        self.pacman.animate(dt, !self.hunt.frightened.is_zero());
    }

    /// The drawn route's junction step: drop `node` off the head
    /// if pacman arrived on a waypoint, then depart toward the next
    /// one's BFS first hop. `false` once the queue is dry or a
    /// waypoint turns out unreachable - the normal junction choice
    /// takes over again.
    fn route_step(&mut self, node: NodeId) -> bool {
        while self.pacman.route.front() == Some(&node) {
            self.pacman.route.pop_front();
        }
        let Some(&waypoint) = self.pacman.route.front() else {
            return false;
        };
        match self
            .maze
            .bfs_next(node, waypoint, true, true)
            .and_then(|hop| self.maze.exits(node, true, true).find(|exit| exit.to == hop))
        {
            Some(exit) => {
                self.pacman.mover = Mover::depart(node, exit.edge, exit.to);
                true
            }
            None => {
                self.pacman.route.pop_front();
                false
            }
        }
    }

    /// A ghost's step: house release, travel, arrival decisions.
    /// A held ghost struggles on the spot; a flicked one shoots
    /// off along the flick's direction at top speed until the
    /// impulse fades.
    fn move_ghost(&mut self, ghost: &mut Ghost, dt: Duration, blinky_pos: Vec2<Pixels>) {
        if ghost.benched || ghost.held {
            return;
        }
        if let Some((dir, left)) = ghost.flick {
            let left = left.saturating_sub(dt);
            ghost.flick = if left.is_zero() { None } else { Some((dir, left)) };
            let arrived = ghost
                .mover
                .advance(&self.maze, &self.arena, self.config.eaten_speed.as_f64() * dt.as_secs_f64());
            // At every junction the flick's heading picks the
            // best-aligned corridor, arrival edge included.
            if (ghost.mover.at_node() || arrived.is_some())
                && let Some(exit) = self.best_exit(ghost.mover.node, dir, None, false, -2.0)
            {
                ghost.mover = Mover::depart(ghost.mover.node, exit.edge, exit.to);
            }
            return;
        }
        if !ghost.released {
            ghost.release_left = ghost.release_left.saturating_sub(dt);
            if !ghost.release_left.is_zero() {
                return;
            }
            ghost.released = true;
        }
        if ghost.mover.at_node()
            && let Some(exit) = self.ghost_departure(ghost, blinky_pos)
        {
            ghost.mover = Mover::depart(ghost.mover.node, exit.edge, exit.to);
        }
        let speed = self.ghost_speed(ghost);
        let arrived = ghost.mover.advance(&self.maze, &self.arena, speed * dt.as_secs_f64());
        if let Some(node) = arrived {
            if node == NodeId::HOUSE && ghost.mode == GhostMode::Eaten {
                // The eyes reached the house - respawn on the
                // schedule; a player ghost of the versus game
                // benches instead when the rule asks for it.
                ghost.mode = self.global_mode();
                if ghost.player && self.config.vs_sit_out.enabled() {
                    ghost.benched = true;
                    ghost.released = false;
                    ghost.steer = None;
                    ghost.pad = Vec2::ZERO;
                }
            }
            // Straight on to the next corridor - no dwell tick.
            if let Some(exit) = self.ghost_departure(ghost, blinky_pos) {
                ghost.mover = Mover::depart(node, exit.edge, exit.to);
            }
        }
    }

    /// A ghost's travel speed for its effective mode - frightened
    /// creeps, eaten eyes rush home, hunters follow the level's
    /// speed factor.
    fn ghost_speed(&self, ghost: &Ghost) -> f64 {
        match self.effective_mode(ghost) {
            GhostMode::Frightened => self.config.frightened_speed.as_f64(),
            GhostMode::Eaten => self.config.eaten_speed.as_f64(),
            _ => self.config.effective_ghost_speed().as_f64() * self.level_ghost_factor(),
        }
    }

    /// The hair wind: each body's travel direction and speed
    /// fraction of the board's top speed, smoothed so the renderer
    /// trails and sways the troll hair off it - parked bodies let
    /// it decay and droop.
    fn breeze(&mut self, dt: Duration) {
        let blend = 1.0 - (-dt.as_secs_f64() / WIND_TAU).exp();
        let top = self.config.eaten_speed.as_f64().max(1.0);
        let target = if self.pacman.mover.at_node() {
            Vec2::ZERO
        } else {
            self.pacman.mover.tangent(&self.arena, &self.maze) * (self.config.effective_pacman_speed().as_f64() / top)
        };
        self.pacman.wind = self.pacman.wind + (target - self.pacman.wind) * blend;
        // The render facing chases the heading along the shortest
        // arc - turnabouts animate instead of snapping.
        let blend = 1.0 - (-dt.as_secs_f64() / FACE_TAU).exp();
        let target = self.pacman.heading(&self.arena, &self.maze).as_f64();
        let mut diff = (target - self.pacman.facing.as_f64()) % TAU;
        if diff > PI {
            diff -= TAU;
        } else if diff < -PI {
            diff += TAU;
        }
        self.pacman.facing = RotationRad::new(self.pacman.facing.as_f64() + diff * blend);
        for index in 0..self.ghosts.len() {
            let target = if self.ghosts[index].mover.at_node() || self.ghosts[index].held {
                Vec2::ZERO
            } else {
                self.ghosts[index].mover.tangent(&self.arena, &self.maze) * (self.ghost_speed(&self.ghosts[index]) / top)
            };
            self.ghosts[index].wind = self.ghosts[index].wind + (target - self.ghosts[index].wind) * blend;
        }
    }

    /// A ghost's departure choice on its current node - the mode's
    /// strategy mapped onto the graph.
    fn ghost_departure(&mut self, ghost: &Ghost, blinky_pos: Vec2<Pixels>) -> Option<Exit> {
        let node = ghost.mover.node;
        let mode = self.effective_mode(ghost);
        // The open exits the ghost may take: house doors only when
        // leaving the house or returning home.
        let mut exits: Vec<Exit> = self
            .maze
            .exits(node, false, self.ghost_portals())
            .filter(|exit| !self.maze.edge(exit.edge).is_door() || ghost.may_enter_house())
            .collect();
        if exits.is_empty() {
            return None;
        }
        // The versus seat's thumb: a dragging pad forces the
        // direction - the exit best aligned with the pull wins,
        // U-turns included. Eaten eyes always run home themselves.
        if ghost.mode != GhostMode::Eaten
            && let Some(dir) = ghost.steer
        {
            return exits
                .iter()
                .map(|exit| (self.arena.edge_tangent(&self.maze, exit.edge, Fraction::ZERO, exit.to).dot::<f64>(&dir), exit))
                .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
                .map(|(_, exit)| *exit);
        }
        // The demo's shy ghosts: whatever exit maximizes their
        // graph distance to pacman wins - ties draw lots.
        if self.clock.phase == GamePhase::Intermission {
            if node != NodeId::HOUSE && exits.len() > 1 {
                exits.retain(|exit| Some(exit.edge) != ghost.mover.arrived_via);
            }
            let away = self.maze.bfs_distances(self.pacman_node(), false, self.ghost_portals());
            let farthest = exits.iter().map(|exit| away[exit.to.index()]).max().unwrap_or(0);
            let far: Vec<&Exit> = exits.iter().filter(|exit| away[exit.to.index()] == farthest).collect();
            return far.get(self.rng.below(far.len())).copied().copied();
        }
        if node == NodeId::HOUSE || mode == GhostMode::Frightened {
            // Out through a random door / a random corridor.
            return exits.get(self.rng.below(exits.len())).copied();
        }
        // The no-reverse rule: never the arrival edge unless it is
        // the only corridor out.
        if exits.len() > 1 {
            exits.retain(|exit| Some(exit.edge) != ghost.mover.arrived_via);
        }
        let target = match mode {
            GhostMode::Eaten => NodeId::HOUSE,
            GhostMode::Scatter => self.maze.scatter_node(ghost.kind.index()),
            _ => self.ghost_target(ghost, blinky_pos),
        };
        // The path search rides the ghost's rules: eaten eyes may
        // take the doors home, hunters must not route through the
        // house they cannot enter.
        let hop = self.maze.bfs_next(node, target, mode != GhostMode::Eaten, self.ghost_portals())?;
        if hop == node {
            // Already standing on the target - a random exit keeps
            // the ghost orbiting its ground instead of ping-ponging
            // on a fixed first corridor.
            return exits.get(self.rng.below(exits.len())).copied();
        }
        exits.iter().find(|exit| exit.to == hop).copied().or_else(|| exits.first().copied())
    }

    /// The chase target of `ghost`'s kind - the classic strategies
    /// adapted to the circular board. A live lure outranks them
    /// all: the hunters smell the decoy instead.
    fn ghost_target(&self, ghost: &Ghost, blinky_pos: Vec2<Pixels>) -> NodeId {
        if let Some(lure) = self.lure {
            return lure.node;
        }
        let pacman_node = self.pacman_node();
        let pacman_pos = self.pacman.position(&self.arena, &self.maze);
        match ghost.kind {
            // Direct pursuit.
            GhostKind::Blinky => pacman_node,
            // Ambush two corridors ahead of pacman's nose.
            GhostKind::Pinky => {
                let dir = self.pacman.mover.tangent(&self.arena, &self.maze);
                self.arena.nearest_node(&self.maze, pacman_pos + dir * self.arena.corridor().as_f64() * 2.0)
            }
            // Flank: mirror Blinky's position through pacman.
            GhostKind::Inky => self.arena.nearest_node(&self.maze, pacman_pos + (pacman_pos - blinky_pos)),
            // Shy: hunt from afar, retreat to the corner when close.
            GhostKind::Clyde => {
                let pos = ghost.position(&self.arena, &self.maze);
                if pos.distance_f64(&pacman_pos) > self.arena.corridor().as_f64() * 4.0 {
                    pacman_node
                } else {
                    self.maze.scatter_node(GhostKind::Clyde.index())
                }
            }
        }
    }

    /// Eating: dots along the travelled edge, energizers on
    /// arrival.
    fn eat(&mut self, events: &mut Vec<GameEvent>) {
        if !self.pacman.alive {
            return;
        }
        let position = self.pacman.position(&self.arena, &self.maze);
        let eat_radius = self.pacman_radius().as_f64() * 0.8;
        for index in 0..self.maze.dots().len() {
            if self.pickups.dots_eaten[index] {
                continue;
            }
            let dot = self.maze.dots()[index];
            let at = self.arena.edge_position(&self.maze, dot.edge, dot.t);
            if position.distance_f64(&at) < eat_radius {
                self.pickups.dots_eaten[index] = true;
                self.pickups.dots_left -= 1;
                self.run.score.add(self.config.dot_points);
                events.push(GameEvent::DotEaten { score: self.run.score });
            }
        }
        for index in 0..self.maze.energizers().len() {
            if self.pickups.energizers_eaten[index] {
                continue;
            }
            let node = self.maze.energizers()[index];
            let at = self.arena.node_position(self.maze.node(node));
            if position.distance_f64(&at) < eat_radius * 1.6 {
                self.pickups.energizers_eaten[index] = true;
                self.run.score.add(self.config.energizer_points);
                self.hunt.frightened = self.config.frightened_duration.mul_f64(self.level_fright_factor());
                self.hunt.chain = 1;
                for ghost in &mut self.ghosts {
                    if ghost.mode != GhostMode::Eaten && ghost.mover.node != NodeId::HOUSE {
                        ghost.mode = GhostMode::Frightened;
                    }
                }
                debug!("energizer eaten - ghosts frightened");
                events.push(GameEvent::EnergizerEaten { score: self.run.score });
            }
        }
    }

    /// Ghost contact: frightened ghosts are eaten, hunters catch
    /// pacman.
    fn collide(&mut self, events: &mut Vec<GameEvent>) {
        if !self.pacman.alive {
            return;
        }
        let position = self.pacman.position(&self.arena, &self.maze);
        let contact = (self.pacman_radius() + self.ghost_radius()).as_f64() * 0.72;
        for ghost in &mut self.ghosts {
            let distance = ghost.position(&self.arena, &self.maze).distance_f64(&position);
            if distance > contact {
                continue;
            }
            let mode = if ghost.mode == GhostMode::Eaten {
                GhostMode::Eaten
            } else if !self.hunt.frightened.is_zero() {
                GhostMode::Frightened
            } else {
                ghost.mode
            };
            match mode {
                GhostMode::Frightened => {
                    ghost.mode = GhostMode::Eaten;
                    ghost.held = false;
                    ghost.flick = None;
                    let points = Score(self.config.ghost_chain_base.0 << (self.hunt.chain - 1).min(4));
                    self.hunt.chain += 1;
                    self.run.score.add(points);
                    self.pacman_joy = Duration::from_millis(900);
                    debug!(ghost = %ghost.kind, %points, "ghost eaten");
                    events.push(GameEvent::GhostEaten {
                        ghost: ghost.kind,
                        score: self.run.score,
                    });
                }
                GhostMode::Eaten => {}
                _ => {
                    self.pacman.alive = false;
                    self.killer = Some(ghost.kind);
                    self.run.lives.lose();
                    self.enter(GamePhase::Dying, self.config.dying_duration);
                    debug!(lives = %self.run.lives, "pacman caught");
                    events.push(GameEvent::PacmanCaught { lives: self.run.lives });
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ParcmanEngine;
    use parcman_model::GameConfig;
    use parcman_model::GameEvent;
    use parcman_model::GamePhase;
    use parcman_model::GhostCount;
    use parcman_model::Lives;
    use parcman_model::RouteDrawing;
    use parcman_model::Score;
    use smearor_commons_geometry::Vec2;
    use std::time::Duration;

    /// A 1080x1080 test surface.
    fn engine() -> ParcmanEngine {
        match ParcmanEngine::new(GameConfig::default(), Vec2::new(1080.0, 1080.0)) {
            Ok(engine) => engine,
            Err(error) => panic!("engine must construct: {error}"),
        }
    }

    /// Steps `seconds` of simulated play at 60 fps and returns the
    /// flattened events.
    fn play(engine: &mut ParcmanEngine, seconds: f64) -> Vec<GameEvent> {
        let dt = Duration::from_secs_f64(1.0 / 60.0);
        let mut events = Vec::new();
        for _ in 0..(seconds * 60.0) as usize {
            events.extend(engine.step(dt));
        }
        events
    }

    #[test]
    fn press_starts_a_run() {
        let mut engine = engine();
        assert_eq!(engine.phase(), GamePhase::Title);
        let events = engine.press();
        assert!(events.iter().any(|event| matches!(event, GameEvent::RunRestarted)));
        assert_eq!(engine.phase(), GamePhase::Ready);
        // A caught pacman cycles through Dying back to Ready - poll
        // until a Playing tick lands.
        for _ in 0..20 {
            play(&mut engine, 0.5);
            if engine.phase() == GamePhase::Playing {
                break;
            }
        }
        assert_eq!(engine.phase(), GamePhase::Playing);
    }

    #[test]
    fn pacman_runs_and_eats_dots() {
        let mut engine = engine();
        engine.press();
        play(&mut engine, 2.5);
        let dots_before = engine.snapshot().dots_left;
        play(&mut engine, 6.0);
        let snapshot = engine.snapshot();
        assert!(snapshot.dots_left < dots_before, "pacman must have eaten dots");
        assert!(snapshot.score.value() > 0);
    }

    #[test]
    fn ghosts_leave_the_house() {
        let mut engine = engine();
        // All four hunters, so every release delay is exercised -
        // and plenty of lives, so a caught pacman cannot stall the
        // release clock past the window.
        engine.update_config(|config| {
            config.ghost_count = GhostCount(4);
            config.lives = Lives(30);
        });
        engine.press();
        for _ in 0..25 {
            if engine.snapshot().ghosts.iter().all(|ghost| !ghost.in_house) {
                break;
            }
            play(&mut engine, 1.0);
        }
        let snapshot = engine.snapshot();
        assert_eq!(snapshot.ghosts.len(), 4);
        assert!(snapshot.ghosts.iter().all(|ghost| !ghost.in_house), "all ghosts must have left");
    }

    #[test]
    fn the_configured_ghost_count_applies() {
        let mut engine = engine();
        engine.press();
        assert_eq!(engine.snapshot().ghosts.len(), 2);
        engine.update_config(|config| config.ghost_count = GhostCount(3));
        assert_eq!(engine.snapshot().ghosts.len(), 3);
    }

    #[test]
    fn the_simulation_is_deterministic() {
        let mut a = engine();
        let mut b = engine();
        a.press();
        b.press();
        play(&mut a, 20.0);
        play(&mut b, 20.0);
        assert_eq!(a.snapshot().dots_left, b.snapshot().dots_left);
        assert_eq!(a.score(), b.score());
    }

    #[test]
    fn resize_keeps_the_run_alive() {
        let mut engine = engine();
        engine.press();
        play(&mut engine, 4.0);
        let dots = engine.snapshot().dots_left;
        engine.resize(Vec2::new(800.0, 800.0));
        assert_eq!(engine.snapshot().dots_left, dots);
    }

    #[test]
    fn title_holds_until_a_press() {
        let mut engine = engine();
        // The title screen waits for the player - no idle clock.
        play(&mut engine, 10.0);
        assert_eq!(engine.phase(), GamePhase::Title);
        engine.press();
        assert_eq!(engine.phase(), GamePhase::Ready);
    }

    #[test]
    fn idle_game_over_runs_the_intermission_demo() {
        let mut engine = engine();
        // Five idle seconds after game over hand the stage to the
        // demo.
        engine.clock.phase = GamePhase::GameOver;
        play(&mut engine, 6.0);
        assert_eq!(engine.phase(), GamePhase::Intermission);
        // The sweep clears every dot - then pacman hunts pills:
        // give him a while to spawn, wait and eat the first one.
        play(&mut engine, 30.0);
        let snapshot = engine.snapshot();
        assert_eq!(snapshot.dots_left, 0, "the sweep must clear the board");
        assert!(snapshot.demo_score > Score::ZERO, "the demo pacman must have eaten a pill");
        // A press ends the show and starts a real run.
        engine.press();
        assert_eq!(engine.phase(), GamePhase::Ready);
    }

    #[test]
    fn pacman_follows_a_drawn_route() {
        let mut engine = engine();
        engine.update_config(|config| config.route_drawing = RouteDrawing::On);
        engine.press();
        for _ in 0..20 {
            play(&mut engine, 0.5);
            if engine.phase() == GamePhase::Playing {
                break;
            }
        }
        assert_eq!(engine.phase(), GamePhase::Playing);
        // A waypoint across the board from his nose.
        let pacman_pos = engine.snapshot().pacman.position;
        let maze = engine.maze().clone();
        let arena = *engine.arena();
        let Some(target) = maze
            .nodes()
            .iter()
            .filter(|node| !node.ring.is_house())
            .map(|node| arena.node_position(*node))
            .max_by(|a, b| {
                a.distance_f64(&pacman_pos)
                    .partial_cmp(&b.distance_f64(&pacman_pos))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        else {
            panic!("the maze must have nodes");
        };
        engine.route_to(target);
        assert!(!engine.snapshot().route.is_empty(), "the route must queue the waypoint");
        // He must reach - or pass through - the waypoint's node.
        let mut reached = false;
        for _ in 0..40 {
            play(&mut engine, 0.25);
            if engine.phase() != GamePhase::Playing {
                break;
            }
            if engine.snapshot().pacman.position.distance_f64(&target) < arena.corridor().as_f64() {
                reached = true;
                break;
            }
        }
        assert!(reached, "pacman must follow the drawn route to the waypoint");
    }

    #[test]
    fn a_steer_or_clear_abandons_the_route() {
        let mut engine = engine();
        engine.update_config(|config| config.route_drawing = RouteDrawing::On);
        engine.press();
        play(&mut engine, 3.0);
        // Queue a waypoint anywhere off his node, then let a panic
        // steer abandon it.
        let pos = engine.snapshot().pacman.position;
        let arena = *engine.arena();
        let maze = engine.maze().clone();
        let Some(target) = maze
            .nodes()
            .iter()
            .filter(|node| !node.ring.is_house())
            .map(|node| arena.node_position(*node))
            .find(|point| point.distance_f64(&pos) > arena.corridor().as_f64() * 2.0)
        else {
            panic!("the maze must have a node off pacman's");
        };
        engine.route_to(target);
        assert!(!engine.snapshot().route.is_empty());
        engine.steer(Vec2::new(0.0, 1.0));
        assert!(engine.snapshot().route.is_empty(), "a steer must clear the route");
        engine.route_to(target);
        assert!(!engine.snapshot().route.is_empty());
        engine.clear_route();
        assert!(engine.snapshot().route.is_empty(), "clear_route must empty the queue");
    }

    #[test]
    fn a_long_run_produces_game_events() {
        let mut engine = engine();
        engine.press();
        let events = play(&mut engine, 120.0);
        // Whatever the chase outcome, the run must have produced
        // scored events - and pacman must have eaten something.
        assert!(events.iter().any(|event| matches!(event, GameEvent::DotEaten { .. })));
    }
}
