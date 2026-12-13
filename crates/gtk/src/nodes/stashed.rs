//! [`Stashed`] - the frozen frame the overlay paints from.

use parcman_engine::Snapshot;
use parcman_model::Arena;
use parcman_model::Maze;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;
use std::sync::Arc;

/// Everything the GSK overlay needs for one frame: the engine
/// snapshot plus the layout context the poses resolve against.
pub struct Stashed {
    /// The frozen engine state.
    pub snapshot: Snapshot,
    /// The maze the dots resolve on.
    pub maze: Arc<Maze>,
    /// The board's pixel layout in widget space.
    pub arena: Arena,
    /// The uneaten dots' pixel positions, indexed by `DotId::index`
    /// like `Snapshot::dot_mask` - resolved once per submit so the
    /// overlay only walks the mask.
    pub dots: Vec<Vec2<Pixels>>,
    /// Whether the ghosts wear the troll hair - resolved from the
    /// config at submit so the painter stays data-driven.
    pub ghost_hair: bool,
}
