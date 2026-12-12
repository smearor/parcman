//! [`DemoState`] - the intermission attract demo's bookkeeping.

use crate::state::DemoStage;
use parcman_model::NodeId;
use parcman_model::Score;
use std::time::Duration;

/// The attract demo's little script state - which beat plays,
/// when the next action fires and where the pill sits.
#[derive(Debug, Clone)]
pub struct DemoState {
    /// The idle clock of the quiet phases - the intermission takes
    /// over once it reaches `INTERMISSION_DELAY`.
    pub idle: Duration,
    /// Which beat of the intermission script plays.
    pub stage: DemoStage,
    /// The countdown to the demo's next action - the next dot
    /// removal, the next pill.
    pub left: Duration,
    /// The interval between dot removals in the sweep - sized so
    /// a full board clears in about five seconds.
    pub sweep: Duration,
    /// The node the demo pill sits on - `None` while none is
    /// spawned.
    pub pill: Option<NodeId>,
    /// The pills the demo pacman already ate - the trailing
    /// scoreboard text counts them.
    pub score: Score,
}

impl DemoState {
    /// A demo that has not started - the sweep begins it.
    pub fn new() -> Self {
        Self {
            idle: Duration::ZERO,
            stage: DemoStage::Sweep,
            left: Duration::ZERO,
            sweep: Duration::ZERO,
            pill: None,
            score: Score::ZERO,
        }
    }
}
