//! [`NodeId`] - identifies one junction of the maze graph.

use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// The index of a node in the maze's node list - `NodeId(0)` is the
/// ghost house at the center, all other nodes are
/// ring/spoke junctions laid out by the [`Maze`].
///
/// [`Maze`]: crate::Maze
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeId(pub u32);

impl NodeId {
    /// The ghost house at the board's center.
    pub const HOUSE: Self = Self(0);

    /// The list index of this node.
    pub fn index(&self) -> usize {
        self.0 as usize
    }
}

impl Display for NodeId {
    /// The node number.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
