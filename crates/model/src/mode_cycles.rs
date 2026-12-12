//! [`ModeCycles`] - how many scatter legs the schedule runs.

use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// The number of scatter/chase swaps before the board stays in
/// chase for good - `0` means the ghosts hunt from the start.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ModeCycles(pub u8);

impl Display for ModeCycles {
    /// The cycle count.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
