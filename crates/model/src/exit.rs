//! [`Exit`] - one way out of a node.

use crate::EdgeId;
use crate::NodeId;
use serde::Deserialize;
use serde::Serialize;

/// One corridor leaving a node: the edge taken and the node it
/// lands on. The maze's adjacency lists are built from these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Exit {
    /// The edge to travel.
    pub edge: EdgeId,
    /// The node the edge ends on.
    pub to: NodeId,
}
