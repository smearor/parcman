//! [`Hunt`] - the hunters' mood: schedule and frightened window.

use parcman_model::ModeCycles;
use std::time::Duration;

/// The ghost AI's mood bookkeeping - the scatter/chase schedule
/// and the frightened window a popped energizer opened.
#[derive(Debug, Clone)]
pub struct Hunt {
    /// The remaining frightened time - `0` while the ghosts hunt
    /// normally.
    pub frightened: Duration,
    /// The current ghost-eating chain multiplier.
    pub chain: u32,
    /// Whether the schedule currently scatters (`false` = chase).
    pub scatter: bool,
    /// The remaining time of the current scatter/chase leg.
    pub left: Duration,
    /// How many scatter legs already ran - same quantity as the
    /// config's `mode_cycles` budget.
    pub cycle: ModeCycles,
}

impl Hunt {
    /// The mood at rest - a fresh board starts in scatter.
    pub fn new() -> Self {
        Self {
            frightened: Duration::ZERO,
            chain: 1,
            scatter: true,
            left: Duration::ZERO,
            cycle: ModeCycles::default(),
        }
    }
}
