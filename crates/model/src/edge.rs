//! [`Edge`] - one corridor segment of the maze graph.

use crate::EdgeId;
use crate::EdgeKind;
use crate::NodeId;
use serde::Deserialize;
use serde::Serialize;

/// One corridor segment between two nodes.
///
/// `a` and `b` are ordered canonically for arcs (lower spoke ->
/// higher spoke, with the wrap edge spanning `spokes-1 -> 0`) and
/// radials (inner -> outer ring) - the direction a body travels is
/// held by its travel state, not the edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Edge {
    /// This edge's own id.
    pub id: EdgeId,
    /// The first endpoint.
    pub a: NodeId,
    /// The second endpoint.
    pub b: NodeId,
    /// The corridor geometry and traversal rule.
    pub kind: EdgeKind,
    /// Whether the corridor is passable - closed edges are walls.
    pub open: bool,
}

impl Edge {
    /// Whether this corridor is a house door - house edges exist
    /// only on the door spokes, so kind and door coincide.
    pub fn is_door(&self) -> bool {
        self.kind == EdgeKind::House
    }

    /// The node on the other side of `from` - `None` when `from` is
    /// not an endpoint.
    pub fn other(&self, from: NodeId) -> Option<NodeId> {
        if self.a == from {
            Some(self.b)
        } else if self.b == from {
            Some(self.a)
        } else {
            None
        }
    }

    /// Whether this edge is a wall for `pacman` (or for ghosts when
    /// `pacman` is false): closed edges wall everyone, the house
    /// walls pacman alone.
    pub fn walls(&self, pacman: bool) -> bool {
        !self.open || (pacman && !self.kind.pacman_allowed())
    }
}
