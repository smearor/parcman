//! [`Dot`] - one eatable dot on a corridor edge.

use crate::DotId;
use crate::EdgeId;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Fraction;

/// One dot pacman eats while travelling its edge - placed at the
/// fraction `t` (0 = the `a` node, 1 = the `b` node) of the edge's
/// arc length, so dots keep their place independent of the pixel
/// layout.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Dot {
    /// This dot's own id.
    pub id: DotId,
    /// The corridor edge it sits on.
    pub edge: EdgeId,
    /// The fraction along the edge - `0.0` at node `a`, `1.0` at `b`.
    pub t: Fraction,
}
