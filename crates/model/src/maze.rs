//! [`Maze`] - the circular labyrinth's topology.
//!
//! The board is a polar grid: `rings` concentric corridor rings cut
//! by `spokes` radial corridors, with the ghost house at the center
//! node. [`Maze::generate`] carves the corridors out of the fully
//! connected grid: candidate walls are closed in a seeded order,
//! mirrored on the vertical axis, and every closing that would
//! disconnect pacman's graph is rejected. Two diameter portal pairs
//! teleport across the outer ring.

use crate::Dot;
use crate::DotId;
use crate::Edge;
use crate::EdgeId;
use crate::EdgeKind;
use crate::Exit;
use crate::Fraction;
use crate::MazeNode;
use crate::MazeRng;
use crate::MazeSpec;
use crate::NodeId;
use crate::RingIndex;
use crate::SpokeIndex;
use crate::UnionFind;
use serde::Deserialize;
use serde::Serialize;
use std::collections::HashMap;
use std::collections::VecDeque;

/// The fraction of closable corridors the generator walls off.
const WALL_FRACTION: Fraction = Fraction::new(0.36);

/// Dots placed on a radial edge - two thirds split the spoke into
/// roughly arc-length segments, matching the arc spacing.
const DOTS_PER_RADIAL: usize = 2;

/// The generated labyrinth: nodes, corridors, dot placements and
/// the spawn/scatter bookkeeping - all in polar terms, so a resize
/// re-lays the same maze on new pixels.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Maze {
    /// The parameters the maze was generated from.
    spec: MazeSpec,
    /// Every junction - `nodes[0]` is the ghost house.
    nodes: Vec<MazeNode>,
    /// Every corridor edge, open or walled.
    edges: Vec<Edge>,
    /// Per-node list of open exits.
    adjacency: Vec<Vec<Exit>>,
    /// The dot placements on open corridors.
    dots: Vec<Dot>,
    /// The nodes carrying an energizer.
    energizers: Vec<NodeId>,
    /// Where pacman enters the board.
    pacman_spawn: NodeId,
    /// Each ghost kind's scatter target - the four quadrant nodes of
    /// the outer ring, indexed by [`GhostKind::index`].
    ///
    /// [`GhostKind::index`]: crate::GhostKind::index
    scatter: [NodeId; 4],
}

impl Maze {
    /// The list index of node `(ring, spoke)` - `ring` must be `>= 1`.
    fn index_of(ring: u8, spoke: u8, spokes: u8) -> usize {
        1 + (usize::from(ring) - 1) * usize::from(spokes) + usize::from(spoke)
    }

    /// Generates the labyrinth for `spec` - deterministic on
    /// `spec.seed`: mirrored candidate walls are closed while
    /// pacman's graph stays connected.
    pub fn generate(spec: MazeSpec) -> Self {
        let mut rng = MazeRng::new(spec.seed);
        let spec = MazeSpec {
            rings: spec.rings.clamped(),
            spokes: spec.spokes.clamped(),
            doors: spec.doors,
            seed: spec.seed,
        };
        let rings = spec.rings.0;
        let spokes = spec.spokes.0;
        // The center is node 0; junction (r, s) lives at
        // 1 + (r-1)*spokes + s.
        let mut nodes = vec![MazeNode {
            id: NodeId::HOUSE,
            ring: RingIndex::HOUSE,
            spoke: SpokeIndex(0),
        }];
        for ring in 1..=rings {
            for spoke in 0..spokes {
                nodes.push(MazeNode {
                    id: NodeId(nodes.len() as u32),
                    ring: RingIndex(ring),
                    spoke: SpokeIndex(spoke),
                });
            }
        }
        let node_id = |ring: u8, spoke: u8| NodeId(Self::index_of(ring, spoke, spokes) as u32);
        let mut edges: Vec<Edge> = Vec::new();
        // House exits: evenly spaced doors on the innermost ring -
        // at most as many as there are hunters inside.
        let doors = spec.doors.clamped(spec.spokes).0;
        for door in 0..doors {
            let spoke = (u16::from(door) * u16::from(spokes) / u16::from(doors)) as u8;
            Self::add_edge(&mut edges, NodeId::HOUSE, node_id(1, spoke), EdgeKind::House);
        }
        // Radial corridors between adjacent rings.
        for ring in 1..rings {
            for spoke in 0..spokes {
                Self::add_edge(&mut edges, node_id(ring, spoke), node_id(ring + 1, spoke), EdgeKind::Radial);
            }
        }
        // Ring corridors between adjacent spokes.
        for ring in 1..=rings {
            for spoke in 0..spokes {
                Self::add_edge(&mut edges, node_id(ring, spoke), node_id(ring, (spoke + 1) % spokes), EdgeKind::Arc);
            }
        }
        let mirror_node = |node: NodeId| {
            let node = nodes[node.index()];
            if node.ring.is_house() {
                node.id
            } else {
                node_id(node.ring.0, node.spoke.mirrored(spokes).0)
            }
        };
        // The mirrored wall partner of every non-house edge.
        let mut between: HashMap<(NodeId, NodeId), EdgeId> = HashMap::with_capacity(edges.len());
        for edge in &edges {
            between.insert((edge.a, edge.b), edge.id);
            between.insert((edge.b, edge.a), edge.id);
        }
        // Each candidate's mirrored wall partner - computed eagerly,
        // before the closing loop mutates the edges.
        let mirror_edge = |edges: &[Edge], id: EdgeId| {
            let edge = edges[id.index()];
            let (a, b) = (mirror_node(edge.a), mirror_node(edge.b));
            between.get(&(a, b)).copied()
        };
        // Closing candidates: corridor edges only - the house exits
        // and the portals stay open by construction.
        let mut candidates: Vec<EdgeId> = edges
            .iter()
            .filter(|edge| matches!(edge.kind, EdgeKind::Arc | EdgeKind::Radial))
            .map(|edge| edge.id)
            .collect();
        rng.shuffle(&mut candidates);
        let pairs: Vec<(EdgeId, Option<EdgeId>)> = candidates.iter().map(|&id| (id, mirror_edge(&edges, id))).collect();
        let target = (candidates.len() as f64 * WALL_FRACTION.as_f64() / 2.0) as usize;
        let mut closed = 0usize;
        for (id, mirror) in pairs {
            if closed >= target {
                break;
            }
            // No dead ends: every junction touched by the pair must
            // keep at least two open exits - pacman always has a
            // forward and a backward route.
            let mut pair_ids = vec![id];
            if let Some(mirror) = mirror {
                pair_ids.push(mirror);
            }
            if !Self::two_ways_kept(&edges, &pair_ids) {
                continue;
            }
            edges[id.index()].open = false;
            if let Some(mirror) = mirror {
                edges[mirror.index()].open = false;
            }
            if Self::connected(&nodes, &edges) {
                closed += 1;
            } else {
                edges[id.index()].open = true;
                if let Some(mirror) = mirror {
                    edges[mirror.index()].open = true;
                }
            }
        }
        // Diameter portals on the outer ring: two mirrored pairs,
        // kept clear of the energizer spokes.
        let energizer_spokes = [0u8, spokes / 4, spokes / 2, 3 * spokes / 4];
        let mut portal_spoke = 1u8;
        let mut portal_pairs: Vec<(NodeId, NodeId)> = Vec::new();
        while portal_pairs.len() < 2 && portal_spoke < spokes / 2 {
            let a = portal_spoke;
            let b = (a + spokes / 2) % spokes;
            let (ma, mb) = ((spokes - a) % spokes, (spokes - b) % spokes);
            let pair = [(a, b), (ma.min(mb), ma.max(mb))];
            let clear = pair
                .iter()
                .all(|&(x, y)| !energizer_spokes.contains(&x) && !energizer_spokes.contains(&y) && x != y);
            if clear {
                for (x, y) in pair {
                    let (a_node, b_node) = (node_id(rings, x), node_id(rings, y));
                    if !portal_pairs.contains(&(a_node, b_node)) {
                        portal_pairs.push((a_node, b_node));
                        Self::add_edge(&mut edges, a_node, b_node, EdgeKind::Portal);
                    }
                }
            }
            portal_spoke += 1;
        }
        // Dots: roughly half the ring number per arc edge keeps the
        // spacing even with the radials - dense enough to read as a
        // trail, sparse enough to clear a level.
        let mut dots = Vec::new();
        for edge in &edges {
            if !edge.open || matches!(edge.kind, EdgeKind::House | EdgeKind::Portal) {
                continue;
            }
            let per_edge = match edge.kind {
                EdgeKind::Arc => usize::from(nodes[edge.a.index()].ring.0).div_ceil(2).max(1),
                _ => DOTS_PER_RADIAL,
            };
            for i in 0..per_edge {
                dots.push(Dot {
                    id: DotId(dots.len() as u32),
                    edge: edge.id,
                    t: crate::Fraction::new((i + 1) as f64 / (per_edge + 1) as f64),
                });
            }
        }
        let energizers = energizer_spokes.iter().map(|&spoke| node_id(rings, spoke)).collect();
        // Pacman enters midway between two doors - the farthest
        // spoke from every hunter's exit.
        let spawn_spoke = (u16::from(spokes) / (2 * u16::from(doors))).min(u16::from(spokes) - 1) as u8;
        let pacman_spawn = node_id(rings.div_ceil(2), spawn_spoke);
        let scatter = [0u8, 1, 2, 3].map(|i| node_id(rings, ((2 * i + 1) * spokes / 8) % spokes));
        let mut maze = Self {
            spec,
            nodes,
            edges,
            adjacency: Vec::new(),
            dots,
            energizers,
            pacman_spawn,
            scatter,
        };
        maze.rebuild_adjacency();
        maze
    }

    /// Appends a corridor edge - the id is its list index.
    fn add_edge(edges: &mut Vec<Edge>, a: NodeId, b: NodeId, kind: EdgeKind) -> EdgeId {
        let id = EdgeId(edges.len() as u32);
        edges.push(Edge { id, a, b, kind, open: true });
        id
    }

    /// Whether closing `ids` would leave every touched junction with
    /// at least two open corridor exits - dead ends are forbidden so
    /// pacman always has an escape route.
    fn two_ways_kept(edges: &[Edge], ids: &[EdgeId]) -> bool {
        let mut lost: HashMap<NodeId, usize> = HashMap::new();
        for id in ids {
            let edge = edges[id.index()];
            *lost.entry(edge.a).or_default() += 1;
            *lost.entry(edge.b).or_default() += 1;
        }
        lost.iter().all(|(node, removed)| {
            edges
                .iter()
                .filter(|edge| edge.open && edge.kind != EdgeKind::House && (edge.a == *node || edge.b == *node))
                .count()
                >= removed + 2
        })
    }

    /// Whether pacman's graph - open non-house edges over the ring
    /// junctions - is a single connected component.
    fn connected(nodes: &[MazeNode], edges: &[Edge]) -> bool {
        let mut sets = UnionFind::new(nodes.len());
        for edge in edges {
            if edge.open && edge.kind != EdgeKind::House {
                sets.union(edge.a.index(), edge.b.index());
            }
        }
        let root = sets.find(1);
        (1..nodes.len()).all(|node| sets.find(node) == root)
    }

    /// Rebuilds the per-node exit lists from the open edges.
    fn rebuild_adjacency(&mut self) {
        self.adjacency = vec![Vec::new(); self.nodes.len()];
        for edge in &self.edges {
            if !edge.open {
                continue;
            }
            self.adjacency[edge.a.index()].push(Exit { edge: edge.id, to: edge.b });
            self.adjacency[edge.b.index()].push(Exit { edge: edge.id, to: edge.a });
        }
    }

    /// The spec the maze was generated from.
    pub fn spec(&self) -> MazeSpec {
        self.spec
    }

    /// Every junction - `nodes()[0]` is the ghost house.
    pub fn nodes(&self) -> &[MazeNode] {
        &self.nodes
    }

    /// The node with `id`.
    pub fn node(&self, id: NodeId) -> MazeNode {
        self.nodes[id.index()]
    }

    /// Every corridor edge.
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    /// The edge with `id`.
    pub fn edge(&self, id: EdgeId) -> Edge {
        self.edges[id.index()]
    }

    /// The open exits of `node` that `pacman` (or a ghost, when
    /// `pacman` is false) may take - walls, forbidden kinds and, when
    /// `portals` is false, the teleport edges are filtered out.
    pub fn exits(&self, node: NodeId, pacman: bool, portals: bool) -> impl Iterator<Item = Exit> + '_ {
        self.adjacency[node.index()].iter().copied().filter(move |exit| {
            let edge = &self.edges[exit.edge.index()];
            !edge.walls(pacman) && (portals || edge.kind != EdgeKind::Portal)
        })
    }

    /// The first hop on a shortest path from `from` to `to` over
    /// edges open for `pacman` - `Some(to)` when already there,
    /// `None` when unreachable. `portals` gates the teleport edges
    /// like in [`exits`](Self::exits). The graph is small, so a
    /// per-arrival breadth-first search is cheap and gives ghosts a
    /// believable chase.
    pub fn bfs_next(&self, from: NodeId, to: NodeId, pacman: bool, portals: bool) -> Option<NodeId> {
        if from == to {
            return Some(to);
        }
        let mut parent = vec![None::<NodeId>; self.nodes.len()];
        let mut queue = VecDeque::from([from]);
        parent[from.index()] = Some(from);
        while let Some(node) = queue.pop_front() {
            if node == to {
                // Walk the parent chain back to the first hop.
                let mut hop = node;
                while let Some(prev) = parent[hop.index()]
                    && prev != from
                {
                    hop = prev;
                }
                return Some(hop);
            }
            for exit in self.exits(node, pacman, portals) {
                if parent[exit.to.index()].is_none() {
                    parent[exit.to.index()] = Some(node);
                    queue.push_back(exit.to);
                }
            }
        }
        None
    }

    /// The hop distance from `from` to every node over edges open
    /// for `pacman` - unreachable nodes keep `u32::MAX`. `portals`
    /// gates the teleport edges like in [`exits`](Self::exits); the
    /// intermission's shy ghosts flee along the longest distance.
    pub fn bfs_distances(&self, from: NodeId, pacman: bool, portals: bool) -> Vec<u32> {
        let mut distance = vec![u32::MAX; self.nodes.len()];
        distance[from.index()] = 0;
        let mut queue = VecDeque::from([from]);
        while let Some(node) = queue.pop_front() {
            for exit in self.exits(node, pacman, portals) {
                if distance[exit.to.index()] == u32::MAX {
                    distance[exit.to.index()] = distance[node.index()] + 1;
                    queue.push_back(exit.to);
                }
            }
        }
        distance
    }

    /// The dot placements on open corridors.
    pub fn dots(&self) -> &[Dot] {
        &self.dots
    }

    /// The nodes carrying an energizer.
    pub fn energizers(&self) -> &[NodeId] {
        &self.energizers
    }

    /// Where pacman enters the board.
    pub fn pacman_spawn(&self) -> NodeId {
        self.pacman_spawn
    }

    /// The scatter target of the ghost kind at `index` - the
    /// quadrant nodes of the outer ring.
    pub fn scatter_node(&self, index: usize) -> NodeId {
        self.scatter[index % self.scatter.len()]
    }

    /// The number of ring/spoke junctions (without the house).
    pub fn junction_count(&self) -> usize {
        self.nodes.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::Maze;
    use super::MazeSpec;
    use crate::MazeSeed;
    use crate::NodeId;

    #[test]
    fn generated_maze_keeps_pacmans_graph_connected() {
        let maze = Maze::generate(MazeSpec::default());
        // Every ring/spoke junction is reachable from the spawn.
        for node in maze.nodes().iter().skip(1) {
            assert!(maze.bfs_next(maze.pacman_spawn(), node.id, true, true).is_some(), "node {} unreachable", node.id);
        }
    }

    #[test]
    fn same_seed_same_maze() {
        let a = Maze::generate(MazeSpec::default());
        let b = Maze::generate(MazeSpec::default());
        assert_eq!(a.edges(), b.edges());
        assert_eq!(a.dots().len(), b.dots().len());
    }

    #[test]
    fn the_house_walls_pacman_but_not_ghosts() {
        let maze = Maze::generate(MazeSpec::default());
        assert_eq!(maze.exits(NodeId::HOUSE, true, true).count(), 0);
        assert!(maze.exits(NodeId::HOUSE, false, true).count() > 0);
    }

    #[test]
    fn no_junction_is_a_dead_end() {
        let maze = Maze::generate(MazeSpec::default());
        // Every junction keeps at least two pacman exits - the
        // generator must never wall a node down to one way out.
        for node in maze.nodes().iter().skip(1) {
            let exits = maze.exits(node.id, true, true).count();
            assert!(exits >= 2, "node {} is a dead end", node.id);
        }
    }

    #[test]
    fn walls_actually_get_closed() {
        let maze = Maze::generate(MazeSpec {
            seed: MazeSeed(7),
            ..MazeSpec::default()
        });
        let closed = maze.edges().iter().filter(|edge| !edge.open).count();
        assert!(closed > 20, "expected a maze, got {closed} walls");
    }
}
