//! [`Score`] - the point counter of a run.

use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// The points a run collected - dots, energizers, eaten ghosts and
/// the level-clear bonus.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Score(pub u32);

impl Score {
    /// A fresh `0` score.
    pub const ZERO: Self = Self(0);

    /// The point value.
    pub fn value(&self) -> u32 {
        self.0
    }

    /// Adds `points`, saturating at `u32::MAX`.
    pub fn add(&mut self, points: Score) {
        self.0 = self.0.saturating_add(points.0);
    }

    /// A copy of this score plus `points`.
    pub fn added(&self, points: Score) -> Self {
        Self(self.0.saturating_add(points.0))
    }
}

impl Display for Score {
    /// The point value (`1250`).
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
