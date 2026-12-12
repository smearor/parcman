//! [`DotId`] - identifies one dot on the maze.

use serde::Deserialize;
use serde::Serialize;

/// The index of a dot in the maze's dot list.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DotId(pub u32);

impl DotId {
    /// The list index of this dot.
    pub fn index(&self) -> usize {
        self.0 as usize
    }
}
