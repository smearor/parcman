//! `parcman-model` - the pure domain core of the parcman game.
//!
//! The circular labyrinth's topology ([`Maze`], generated from a
//! [`MazeSpec`]), its pixel layout ([`Arena`]), the run's rules
//! ([`GameConfig`]), phases ([`GamePhase`]), the events the engine
//! reports ([`GameEvent`]) and the bookkeeping types ([`Score`],
//! [`Lives`], [`Level`]) - plain serializable value types on top of
//! `smearor-commons-geometry`, free of GUI and async code so
//! headless consumers can depend on them.

mod accent_color;
mod arena;
mod board_rotate;
mod dead_reset;
mod door_count;
mod dot;
mod dot_id;
mod edge;
mod edge_id;
mod edge_kind;
mod exit;
mod game_config;
mod game_event;
mod game_phase;
mod ghost_count;
mod ghost_flick;
mod ghost_hold;
mod ghost_kind;
mod ghost_lure;
mod ghost_mode;
mod ghost_portals;
mod level;
mod lives;
mod logo;
mod maze;
mod maze_node;
mod maze_rng;
mod maze_seed;
mod maze_spec;
mod mode_cycles;
mod node_id;
mod player_count;
mod ring_count;
mod ring_index;
mod route_drawing;
mod score;
mod slow_motion;
mod spoke_count;
mod spoke_index;
mod touch_portal;
mod troll_hair;
mod union_find;
mod vs_sit_out;

pub use accent_color::AccentColor;
pub use arena::Arena;
pub use board_rotate::BoardRotate;
pub use dead_reset::DeadReset;
pub use door_count::DoorCount;
pub use dot::Dot;
pub use dot_id::DotId;
pub use edge::Edge;
pub use edge_id::EdgeId;
pub use edge_kind::EdgeKind;
pub use exit::Exit;
pub use game_config::GameConfig;
pub use game_event::GameEvent;
pub use game_phase::GamePhase;
pub use ghost_count::GhostCount;
pub use ghost_flick::GhostFlick;
pub use ghost_hold::GhostHold;
pub use ghost_kind::GhostKind;
pub use ghost_lure::GhostLure;
pub use ghost_mode::GhostMode;
pub use ghost_portals::GhostPortals;
pub use level::Level;
pub use lives::Lives;
pub use logo::render_parcman_svg;
pub use maze::Maze;
pub use maze_node::MazeNode;
pub use maze_rng::MazeRng;
pub use maze_seed::MazeSeed;
pub use maze_spec::MazeSpec;
pub use mode_cycles::ModeCycles;
pub use node_id::NodeId;
pub use player_count::PlayerCount;
pub use ring_count::RingCount;
pub use ring_index::RingIndex;
pub use route_drawing::RouteDrawing;
pub use score::Score;
pub use slow_motion::SlowMotion;
pub use smearor_commons_geometry::Distance;
pub use smearor_commons_geometry::Fraction;
pub use smearor_commons_physics::Speed;
pub use spoke_count::SpokeCount;
pub use spoke_index::SpokeIndex;
pub use touch_portal::TouchPortal;
pub use troll_hair::TrollHair;
pub use union_find::UnionFind;
pub use vs_sit_out::VsSitOut;
