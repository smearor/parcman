//! `parcman-engine` - the headless parcman simulation.
//!
//! The circular maze graph, the travel rules and the ghost AI - no
//! GUI, no async. [`ParcmanEngine::step`] advances the world and
//! reports [`GameEvent`]s; [`ParcmanEngine::snapshot`] freezes a
//! frame for the renderer.
//!
//! [`GameEvent`]: parcman_model::GameEvent

mod engine;
mod engine_error;
mod ghost;
mod lure;
mod mover;
mod pacman;
mod portal;
mod snapshot;
mod state;
mod travel_intent;

pub use engine::ParcmanEngine;
pub use engine_error::EngineError;
pub use ghost::Ghost;
pub use mover::Mover;
pub use pacman::MOUTH_MAX;
pub use pacman::Pacman;
pub use snapshot::GhostPad;
pub use snapshot::GhostPose;
pub use snapshot::PacmanPose;
pub use snapshot::PortalEnds;
pub use snapshot::Snapshot;
pub use travel_intent::TravelIntent;
