//! The dynamic pass - translates the stashed engine
//! [`Snapshot`](parcman_engine::Snapshot) into GSK nodes inside
//! [`CachedScene`](smearor_commons_drawing::CachedScene)'s overlay.
//!
//! Dots, energizers, pacman, the four ghosts, the HUD and the phase
//! banners all paint as render nodes in widget space - the board's
//! pixel layout is already surface space, so no extra transform
//! applies.

mod dots;
mod dynamic;
mod ghost;
mod hud;
mod pacman;
mod pads;
pub(crate) mod paths;
mod powers;
mod stashed;
mod text;
mod text_ring;
mod troll_hair;
mod troll_hair_spec;

pub use dynamic::append_dynamic;
pub use stashed::Stashed;
pub(crate) use troll_hair_spec::TrollHairSpec;
