//! [`Run`] - one playthrough's bookkeeping.

use parcman_model::Level;
use parcman_model::Lives;
use parcman_model::Score;

/// The run's results: score, record, lives and level - everything
/// a single playthrough counts.
#[derive(Debug, Clone)]
pub struct Run {
    /// The current score.
    pub score: Score,
    /// The best score reached - the persisted record pre-seeded at
    /// launch, beaten as the session outscores it.
    pub high: Score,
    /// The lives left.
    pub lives: Lives,
    /// The current level.
    pub level: Level,
    /// Whether the extra life was already awarded this run.
    pub extra_life_given: bool,
}

impl Run {
    /// The bookkeeping of a not yet started run.
    pub fn new() -> Self {
        Self {
            score: Score::ZERO,
            high: Score::ZERO,
            lives: Lives(0),
            level: Level::ONE,
            extra_life_given: false,
        }
    }
}
