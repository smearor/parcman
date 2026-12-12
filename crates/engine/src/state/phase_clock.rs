//! [`PhaseClock`] - the run's position in the phase script.

use parcman_model::GamePhase;
use std::time::Duration;

/// Where the run stands: the current phase, its countdowns and
/// the free-running animation clock.
#[derive(Debug, Clone)]
pub struct PhaseClock {
    /// The phase the run is in.
    pub phase: GamePhase,
    /// The remaining time of the timed phases (ready, dying,
    /// cleared).
    pub left: Duration,
    /// The duration the current timed phase started with - the
    /// banner animates off the progress.
    pub total: Duration,
    /// The animation clock - pulses and flashes run off it.
    pub elapsed: Duration,
}

impl PhaseClock {
    /// A fresh clock parked on the title screen.
    pub fn new() -> Self {
        Self {
            phase: GamePhase::Title,
            left: Duration::ZERO,
            total: Duration::from_millis(1),
            elapsed: Duration::ZERO,
        }
    }
}
