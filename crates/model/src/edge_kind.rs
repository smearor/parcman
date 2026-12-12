//! [`EdgeKind`] - the corridor geometry of a maze edge.

use serde::Deserialize;
use serde::Serialize;

/// The shape and traversal rule of a maze edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EdgeKind {
    /// A corridor arc along a ring - tangential movement between
    /// adjacent spokes on the same ring.
    Arc,
    /// A radial corridor between adjacent rings on the same spoke -
    /// inward/outward movement.
    Radial,
    /// A corridor from the ghost house (center) to the innermost
    /// ring - ghosts only: pacman can never enter the house.
    House,
    /// A portal between two distant nodes - crossing it teleports
    /// instantly, its length is zero.
    Portal,
}

impl EdgeKind {
    /// Whether pacman may enter an edge of this kind - the house is
    /// ghost territory.
    pub fn pacman_allowed(&self) -> bool {
        !matches!(self, Self::House)
    }
}
