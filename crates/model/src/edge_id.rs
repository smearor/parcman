//! [`EdgeId`] - identifies one corridor of the maze graph.

use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// The index of an edge in the maze's edge list - one corridor
/// segment between two neighbouring junctions, or a portal.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EdgeId(pub u32);

impl EdgeId {
    /// The list index of this edge.
    pub fn index(&self) -> usize {
        self.0 as usize
    }
}

impl Display for EdgeId {
    /// The edge number.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
