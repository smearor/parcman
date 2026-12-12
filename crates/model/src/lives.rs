//! [`Lives`] - the spare pacmen left.

use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// The number of lives left in the run - `0` means game over.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Lives(pub u8);

impl Lives {
    /// Whether a life is left.
    pub fn alive(&self) -> bool {
        self.0 > 0
    }

    /// Loses a life, saturating at `0`.
    pub fn lose(&mut self) {
        self.0 = self.0.saturating_sub(1);
    }

    /// Gains a life, saturating at `u8::MAX`.
    pub fn gain(&mut self) {
        self.0 = self.0.saturating_add(1);
    }
}

impl Display for Lives {
    /// The remaining life count.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
