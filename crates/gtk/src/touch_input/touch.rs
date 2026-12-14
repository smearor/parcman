//! [`Touch`] - one contact's role on the board.

use parcman_model::GhostKind;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;
use std::collections::VecDeque;
use std::time::Instant;

/// One contact's role on the board.
#[derive(Debug)]
pub(super) enum Touch {
    /// A free finger drawing pacman's route - or, when it lingers
    /// without moving, the lure's drop spot.
    Route {
        /// Where the finger rests now.
        pos: Vec2<Pixels>,
        /// Where it first landed - the lure's stillness measure.
        start: Vec2<Pixels>,
        /// When it landed.
        down: Instant,
    },
    /// A finger gripping a ghost - holding it in place, and a fast
    /// release flicks it along the swipe.
    Grab {
        /// The grabbed ghost.
        kind: GhostKind,
        /// The recent positions - the flick's velocity sample.
        trail: VecDeque<(Instant, Vec2<Pixels>)>,
    },
    /// A versus player's finger on their rim pad - dragging the
    /// puck bends their ghost's direction.
    Pad {
        /// The pad's ghost.
        kind: GhostKind,
    },
}
