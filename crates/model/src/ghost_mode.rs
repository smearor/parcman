//! [`GhostMode`] - what a ghost is currently doing.

use serde::Deserialize;
use serde::Serialize;

/// A ghost's behaviour state - the board alternates scatter and
/// chase on a fixed schedule; an energizer flips everyone to
/// frightened, a caught ghost returns its eyes to the house.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GhostMode {
    /// Patrol towards the kind's home corner.
    Scatter,
    /// Hunt pacman with the kind's own strategy.
    Chase,
    /// Flee pacman at reduced speed - eatable until the timer runs
    /// out.
    Frightened,
    /// Eaten - the eyes hurry back to the ghost house to respawn.
    Eaten,
}
