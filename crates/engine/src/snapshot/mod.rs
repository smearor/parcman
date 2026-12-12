//! The render-side view of the engine - frozen per submitted frame.

mod frame;
mod ghost_pose;
mod pacman_pose;

pub use frame::Snapshot;
pub use ghost_pose::GhostPose;
pub use pacman_pose::PacmanPose;
