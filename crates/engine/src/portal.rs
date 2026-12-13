//! [`Portal`] - the two-finger touch portal's live state.

use parcman_model::NodeId;
use std::time::Duration;

/// A live touch portal - two open maze ends and its remaining
/// lifetime. Either end teleports whoever steps on it to the
/// other; the pair carries no direction.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Portal {
    /// One open end's maze node.
    pub a: NodeId,
    /// The other open end's maze node.
    pub b: NodeId,
    /// How long the portal stays open before collapsing.
    pub left: Duration,
}

impl Portal {
    /// The far end when `node` is one of the portal's ends.
    pub fn other(&self, node: NodeId) -> Option<NodeId> {
        if node == self.a {
            Some(self.b)
        } else if node == self.b {
            Some(self.a)
        } else {
            None
        }
    }
}
