//! [`Lure`] - the dropped decoy's live state.

use parcman_model::NodeId;
use std::time::Duration;

/// The dropped decoy - the maze node the hunters smell and how
/// long the scent still pulls.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Lure {
    /// The node the decoy sits on - the hunters' chase target
    /// while it lasts.
    pub node: NodeId,
    /// How long the scent still pulls before fading.
    pub left: Duration,
}
