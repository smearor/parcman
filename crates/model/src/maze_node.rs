//! [`MazeNode`] - one junction of the maze graph in polar terms.

use crate::NodeId;
use crate::RingIndex;
use crate::SpokeIndex;
use serde::Deserialize;
use serde::Serialize;

/// One junction of the maze graph, identified by its polar
/// coordinates - pixel positions are derived per [`Arena`] layout.
///
/// [`Arena`]: crate::Arena
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MazeNode {
    /// This node's own id.
    pub id: NodeId,
    /// The concentric ring it sits on - `0` is the ghost house.
    pub ring: RingIndex,
    /// The angular sector it sits on - meaningless on the house.
    pub spoke: SpokeIndex,
}
