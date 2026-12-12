//! [`Mover`] - a body's position on the maze graph.
//!
//! A body is either parked on a node or traversing one edge -
//! `progress` is the fraction of the edge's arc length already
//! covered. All pixel geometry resolves through the [`Arena`].

use parcman_model::Arena;
use parcman_model::EdgeId;
use parcman_model::Fraction;
use parcman_model::Maze;
use parcman_model::NodeId;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;

/// A body's travel state on the graph.
#[derive(Debug, Clone, Copy)]
pub struct Mover {
    /// The node the body departed from - where it parks when no
    /// edge is taken.
    pub node: NodeId,
    /// The edge being traversed - `None` while parked on `node`.
    pub edge: Option<EdgeId>,
    /// The node the current edge is travelled towards.
    pub toward: NodeId,
    /// The fraction of the edge already covered (`0.0..=1.0`).
    pub progress: Fraction,
    /// The edge the body arrived on - set at each node arrival,
    /// lets callers honour the no-reverse rule.
    pub arrived_via: Option<EdgeId>,
}

impl Mover {
    /// A body parked on `node`.
    pub fn parked(node: NodeId) -> Self {
        Self {
            node,
            edge: None,
            toward: node,
            progress: Fraction::ZERO,
            arrived_via: None,
        }
    }

    /// A body departing `from` along `edge` towards `toward`.
    pub fn depart(from: NodeId, edge: EdgeId, toward: NodeId) -> Self {
        Self {
            node: from,
            edge: Some(edge),
            toward,
            progress: Fraction::ZERO,
            arrived_via: None,
        }
    }

    /// Whether the body is parked on a node.
    pub fn at_node(&self) -> bool {
        self.edge.is_none()
    }

    /// The pixel position on the board.
    pub fn position(&self, arena: &Arena, maze: &Maze) -> Vec2<Pixels> {
        match self.edge {
            Some(edge) => {
                // `edge_position` counts `t` canonically from
                // `edge.a` to `edge.b` - a body travelling towards
                // `a` covers the edge the other way around.
                let t = if self.toward == maze.edge(edge).b {
                    self.progress
                } else {
                    self.progress.inverse()
                };
                arena.edge_position(maze, edge, t)
            }
            None => arena.node_position(maze.node(self.node)),
        }
    }

    /// The unit travel direction - parked bodies report the zero
    /// vector.
    pub fn tangent(&self, arena: &Arena, maze: &Maze) -> Vec2<Pixels> {
        match self.edge {
            Some(edge) => arena.edge_tangent(maze, edge, self.progress, self.toward),
            None => Vec2::ZERO,
        }
    }

    /// Reverses the travel direction on the current edge - a no-op
    /// on a parked body. The travelled fraction counts from the
    /// other end afterwards.
    pub fn reverse(&mut self) {
        if self.edge.is_some() {
            std::mem::swap(&mut self.node, &mut self.toward);
            self.progress = self.progress.inverse();
        }
    }

    /// Advances `pixels` along the edge - returns the node the body
    /// arrives at when the edge completes, `None` while still
    /// travelling (or parked).
    pub fn advance(&mut self, maze: &Maze, arena: &Arena, pixels: f64) -> Option<NodeId> {
        let edge = self.edge?;
        let length = arena.edge_length(maze, edge).as_f64().max(1.0);
        self.progress = self.progress + Fraction::new(pixels / length);
        if self.progress < Fraction::ONE {
            return None;
        }
        let arrived = self.toward;
        self.node = arrived;
        self.arrived_via = self.edge.take();
        self.progress = Fraction::ZERO;
        Some(arrived)
    }
}

#[cfg(test)]
mod tests {
    use super::Mover;
    use parcman_model::Arena;
    use parcman_model::Distance;
    use parcman_model::Fraction;
    use parcman_model::Maze;
    use parcman_model::MazeSpec;
    use smearor_commons_geometry::Pixels;
    use smearor_commons_geometry::Vec2;

    const AREA: Vec2<Pixels> = Vec2::new(1400.0, 1000.0);

    /// `edge_position` counts `t` canonically `a -> b` - a body
    /// departing `b` towards `a` must still render at `b`.
    #[test]
    fn position_respects_the_travel_direction() {
        let maze = Maze::generate(MazeSpec::default());
        let arena = Arena::new(AREA, &maze.spec(), Distance::new(20.0));
        let edge = maze
            .edges()
            .iter()
            .find(|edge| edge.open && edge.a != edge.b)
            .copied()
            .unwrap_or_else(|| maze.edges()[0]);
        let forward = Mover::depart(edge.a, edge.id, edge.b);
        let backward = Mover::depart(edge.b, edge.id, edge.a);
        let near = |p: Vec2<_>, q: Vec2<_>| p.distance_f64(&q) < 1e-6;
        assert!(near(forward.position(&arena, &maze), arena.node_position(maze.node(edge.a))));
        assert!(near(backward.position(&arena, &maze), arena.node_position(maze.node(edge.b))));

        // Halfway either way both directions agree on the midpoint.
        let mut forward = forward;
        let mut backward = backward;
        forward.progress = Fraction::HALF;
        backward.progress = Fraction::HALF;
        assert!(near(forward.position(&arena, &maze), backward.position(&arena, &maze)));
    }
}
