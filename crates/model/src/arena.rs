//! [`Arena`] - the pixel layout of the circular labyrinth.
//!
//! The [`Maze`] is pure topology; the arena maps its polar
//! coordinates onto a surface size: the board is a centered disc of
//! `rings` corridor circles spaced `corridor` pixels apart, cut by
//! `spokes` radial corridors. Spoke `0` points to the bottom of the
//! board.

use crate::EdgeId;
use crate::EdgeKind;
use crate::Fraction;
use crate::Maze;
use crate::MazeNode;
use crate::MazeSpec;
use crate::NodeId;
use crate::RingCount;
use crate::RingIndex;
use crate::SpokeCount;
use crate::SpokeIndex;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use std::f64::consts::PI;

/// The angular offset of spoke `0` - pointing to the board's bottom
/// edge in screen coordinates.
const SPOKE_ZERO_ANGLE: f64 = PI / 2.0;

/// The laid-out board inside a surface area - everything in pixels
/// and sharing the drawing surface's coordinate space, so the
/// engine and the renderers use identical numbers.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Arena {
    /// The board's midpoint on the surface.
    center: Vec2<Pixels>,
    /// The outer radius of the board disc in pixels.
    radius: Distance<Pixels>,
    /// The ring spacing in pixels - corridor pitch, wall and actor
    /// sizes derive from it.
    corridor: Distance<Pixels>,
    /// The ghost house radius in pixels.
    house_radius: Distance<Pixels>,
    /// The concentric corridor ring count.
    rings: RingCount,
    /// The angular sector count.
    spokes: SpokeCount,
    /// The two-finger twist's view rotation - a pure layout offset
    /// every board coordinate shares, so drawing and hit mapping
    /// stay consistent.
    #[serde(default = "no_spin")]
    spin: RotationRad,
}

/// No view twist - the board sits as authored.
fn no_spin() -> RotationRad {
    RotationRad::ZERO
}

impl Arena {
    /// Lays the board out inside `area`: a centered disc `margin`
    /// off the smaller extent - rings spaced so the outer corridor
    /// keeps roughly a half-corridor wall band to the rim.
    pub fn new(area: Vec2<Pixels>, spec: &MazeSpec, margin: Distance<Pixels>) -> Self {
        let radius = ((area.x.min(area.y) / 2.0) - margin.as_f64()).max(1.0);
        let corridor = Distance::new(radius / (f64::from(spec.rings.clamped().0) + 0.9));
        Self {
            center: area / 2.0,
            radius: Distance::new(radius),
            corridor,
            house_radius: corridor * 0.9,
            rings: spec.rings.clamped(),
            spokes: spec.spokes.clamped(),
            spin: RotationRad::ZERO,
        }
    }

    /// The board's midpoint.
    pub fn center(&self) -> Vec2<Pixels> {
        self.center
    }

    /// The outer radius of the board disc.
    pub fn radius(&self) -> Distance<Pixels> {
        self.radius
    }

    /// The corridor pitch - the ring spacing.
    pub fn corridor(&self) -> Distance<Pixels> {
        self.corridor
    }

    /// The ghost house radius.
    pub fn house_radius(&self) -> Distance<Pixels> {
        self.house_radius
    }

    /// The corridor ring count.
    pub fn rings(&self) -> RingCount {
        self.rings
    }

    /// The angular sector count.
    pub fn spokes(&self) -> SpokeCount {
        self.spokes
    }

    /// The view rotation the two-finger twist left on the board.
    pub fn spin(&self) -> RotationRad {
        self.spin
    }

    /// Rotates the board's view by `delta` - topology untouched,
    /// every laid-out coordinate turns together.
    pub fn spin_by(&mut self, delta: RotationRad) {
        self.spin += delta;
    }

    /// The surface-space square the disc is inscribed in.
    pub fn bounds(&self) -> Rect<Pixels> {
        let diameter = self.radius.as_f64() * 2.0;
        Rect::from_xywh(self.center.x - self.radius.as_f64(), self.center.y - self.radius.as_f64(), diameter, diameter)
    }

    /// The angle of `spoke` - `0` points down, increasing spokes run
    /// counter-clockwise on screen; the board's view `spin` turns
    /// them all together.
    pub fn spoke_angle(&self, spoke: SpokeIndex) -> RotationRad {
        RotationRad::new(SPOKE_ZERO_ANGLE - 2.0 * PI * f64::from(spoke.0) / f64::from(self.spokes.0.max(1))) + self.spin
    }

    /// The angle step between adjacent spokes.
    pub fn spoke_step(&self) -> RotationRad {
        RotationRad::new(-2.0 * PI / f64::from(self.spokes.0.max(1)))
    }

    /// The radius of `ring` - the ghost house sits at `0`.
    pub fn ring_radius(&self, ring: RingIndex) -> Distance<Pixels> {
        if ring.is_house() {
            return Distance::new(0.0);
        }
        self.corridor * f64::from(ring.0)
    }

    /// The pixel position of `node`.
    pub fn node_position(&self, node: MazeNode) -> Vec2<Pixels> {
        if node.ring.is_house() {
            return self.center;
        }
        self.center + Vec2::from_polar(self.ring_radius(node.ring).as_f64(), self.spoke_angle(node.spoke))
    }

    /// The closest junction to `point` - ghost targeting needs it
    /// for strategies expressed in pixel terms.
    pub fn nearest_node(&self, maze: &Maze, point: Vec2<Pixels>) -> NodeId {
        maze.nodes()
            .iter()
            .min_by(|a, b| {
                let da = self.node_position(**a).distance_f64(&point);
                let db = self.node_position(**b).distance_f64(&point);
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|node| node.id)
            .unwrap_or(NodeId::HOUSE)
    }

    /// The pixel position along `edge` at fraction `t` (`0` = node
    /// `a`, `1` = node `b`) - polar-interpolated on arcs,
    /// teleported halfway on portals.
    pub fn edge_position(&self, maze: &Maze, edge: EdgeId, t: Fraction) -> Vec2<Pixels> {
        let edge = maze.edge(edge);
        let (a, b) = (maze.node(edge.a), maze.node(edge.b));
        match edge.kind {
            EdgeKind::Arc => {
                let theta = self.arc_angle(a.spoke, b.spoke, t);
                self.center + Vec2::from_polar(self.ring_radius(a.ring).as_f64(), theta)
            }
            EdgeKind::Portal => {
                if t < Fraction::HALF {
                    self.node_position(a)
                } else {
                    self.node_position(b)
                }
            }
            EdgeKind::Radial | EdgeKind::House => {
                let r = self.ring_radius(a.ring).as_f64() + t.as_f64() * (self.ring_radius(b.ring).as_f64() - self.ring_radius(a.ring).as_f64());
                self.center + Vec2::from_polar(r, self.spoke_angle(b.spoke))
            }
        }
    }

    /// The arc angle at fraction `t` between spokes `a` and `b` -
    /// always the short way around (one spoke step).
    fn arc_angle(&self, a: SpokeIndex, b: SpokeIndex, t: Fraction) -> RotationRad {
        let step = self.spoke_step().as_f64();
        let theta_a = self.spoke_angle(a).as_f64();
        let delta = if b.0 == (a.0 + 1) % self.spokes.0.max(1) { step } else { -step };
        RotationRad::new(theta_a + t.as_f64() * delta)
    }

    /// The corridor's arc length in pixels.
    pub fn edge_length(&self, maze: &Maze, edge: EdgeId) -> Distance<Pixels> {
        let edge = maze.edge(edge);
        match edge.kind {
            EdgeKind::Arc => {
                let ring = maze.node(edge.a).ring;
                self.ring_radius(ring) * self.spoke_step().as_f64().abs()
            }
            EdgeKind::Radial => self.corridor,
            EdgeKind::House => self.ring_radius(RingIndex(1)),
            EdgeKind::Portal => self.corridor * 0.5,
        }
    }

    /// The unit travel direction on `edge` at fraction `t` when
    /// moving towards node `toward`.
    pub fn edge_tangent(&self, maze: &Maze, edge: EdgeId, t: Fraction, toward: NodeId) -> Vec2<Pixels> {
        let edge = maze.edge(edge);
        let (a, b) = (maze.node(edge.a), maze.node(edge.b));
        let sign = if toward == edge.b { 1.0 } else { -1.0 };
        match edge.kind {
            EdgeKind::Arc => {
                let theta = self.arc_angle(a.spoke, b.spoke, t).as_f64();
                let step = self.spoke_step().as_f64();
                let delta = if b.spoke.0 == (a.spoke.0 + 1) % self.spokes.0.max(1) { step } else { -step };
                let tangent = Vec2::<Pixels>::new(-theta.sin(), theta.cos());
                tangent * (sign * delta.signum())
            }
            EdgeKind::Radial | EdgeKind::House => {
                let theta = self.spoke_angle(b.spoke);
                let outward = Vec2::<Pixels>::from_polar(1.0, theta);
                outward * sign
            }
            EdgeKind::Portal => {
                let (pa, pb) = (self.node_position(a), self.node_position(b));
                (pb - pa).normalized() * sign
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Arena;
    use crate::Maze;
    use crate::MazeSpec;
    use smearor_commons_geometry::Distance;
    use smearor_commons_geometry::Pixels;
    use smearor_commons_geometry::Vec2;

    const AREA: Vec2<Pixels> = Vec2::new(1400.0, 1000.0);

    #[test]
    fn the_disc_is_centered_and_inscribed() {
        let arena = Arena::new(AREA, &MazeSpec::default(), Distance::new(20.0));
        assert_eq!(arena.center(), AREA / 2.0);
        assert!(arena.radius().as_f64() < 500.0);
        let bounds = arena.bounds();
        assert!((bounds.min.x - (700.0 - arena.radius().as_f64())).abs() < 1e-9);
    }

    #[test]
    fn edge_endpoints_match_their_nodes() {
        let maze = Maze::generate(MazeSpec::default());
        let arena = Arena::new(AREA, &maze.spec(), Distance::new(20.0));
        for edge in maze.edges() {
            if edge.kind != crate::EdgeKind::Arc {
                continue;
            }
            let start = arena.edge_position(&maze, edge.id, crate::Fraction::ZERO);
            let end = arena.edge_position(&maze, edge.id, crate::Fraction::ONE);
            assert!(start.distance_f64(&arena.node_position(maze.node(edge.a))) < 1e-6);
            assert!(end.distance_f64(&arena.node_position(maze.node(edge.b))) < 1e-6);
        }
    }
}
