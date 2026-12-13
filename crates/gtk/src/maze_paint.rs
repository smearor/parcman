//! The static maze raster - backdrop disc, wall strokes, the ghost
//! house and the portal markers, painted once per cache key.

use crate::palette::Board;
use cairo::Context;
use cairo::FillRule;
use cairo::LineCap;
use parcman_model::AccentColor;
use parcman_model::Arena;
use parcman_model::Edge;
use parcman_model::EdgeKind;
use parcman_model::Maze;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;
use std::f64::consts::PI;

/// Paints the static board on `ctx`: the backdrop disc, the faint
/// corridor guides, the wall strokes with their glow, the house and
/// the portal markers - everything in widget pixels.
pub fn paint(ctx: &Context, maze: &Maze, arena: &Arena, wall_fraction: Fraction, opacity: Alpha) {
    // The backdrop disc - the rim band doubles as the dark stage
    // the four mirrored HUD blocks sit on.
    let backdrop = Board::BACKDROP.with_alpha(opacity.as_f64());
    set(ctx, backdrop);
    ctx.arc(arena.center().x, arena.center().y, arena.radius().as_f64() + arena.corridor().as_f64() * 1.25, 0.0, 2.0 * PI);
    ctx.fill().ok();
    // The corridor guides - open ring/spoke edges get a faint
    // stroke so the walkable grid reads at a glance. The house
    // edges stay undrawn: a star of lines into the center would
    // clutter the stage.
    let guide = Board::GUIDE.with_alpha(opacity.as_f64());
    let wall_width = (arena.corridor() * wall_fraction.clamped().as_f64()).as_f64();
    for edge in maze.edges() {
        if !edge.open || edge.kind == EdgeKind::House {
            continue;
        }
        set(ctx, guide);
        ctx.set_line_width(wall_width * 0.35);
        stroke_edge(ctx, maze, arena, edge);
    }
    // The walls - closed edges read as bars across the corridor,
    // never as strokes along it: a blocked arc gets a radial bar
    // crossing the ring, a blocked radial a tangential bar crossing
    // the spoke. Each layer is ONE batched fill: overlapping bars
    // melt into a single silhouette instead of stacking strokes,
    // and the glow can never double up at a crossing.
    ctx.set_line_cap(LineCap::Round);
    let bar_half = arena.corridor().as_f64() * 0.34;
    for edge in maze.edges() {
        if !edge.open {
            wall_footprint(ctx, maze, arena, edge, bar_half + wall_width * 0.55, wall_width * 0.95);
        }
    }
    set(ctx, Board::WALL_GLOW.with_alpha(opacity.as_f64() * 0.28));
    ctx.fill().ok();
    for edge in maze.edges() {
        if !edge.open {
            wall_footprint(ctx, maze, arena, edge, bar_half, wall_width * 0.4);
        }
    }
    set(ctx, Board::WALL.with_alpha(opacity.as_f64()));
    ctx.fill().ok();
    // The house: a wide annulus - the stage the HUD's curved texts
    // and the phase tints paint on. Only the outer rim is stroked;
    // the inner circle stays soft so the stage reads less busy.
    let (inner, outer) = crate::nodes::paths::house_band(arena);
    set(ctx, Board::HOUSE.with_alpha(opacity.as_f64()));
    ctx.arc(arena.center().x, arena.center().y, outer.as_f64(), 0.0, 2.0 * PI);
    ctx.new_sub_path();
    ctx.arc(arena.center().x, arena.center().y, inner.as_f64(), 0.0, 2.0 * PI);
    ctx.set_fill_rule(FillRule::EvenOdd);
    ctx.fill().ok();
    set(ctx, Board::WALL.with_alpha(opacity.as_f64() * 0.9));
    ctx.set_line_width(wall_width * 0.3);
    ctx.arc(arena.center().x, arena.center().y, outer.as_f64(), 0.0, 2.0 * PI);
    ctx.stroke().ok();
    paint_doors(ctx, maze, arena, outer.as_f64(), wall_width, opacity);
    paint_portals(ctx, maze, arena, wall_width, opacity);
}

/// The house doors - short warm arcs on the annulus' outer rim
/// where the house edges leave the center.
fn paint_doors(ctx: &Context, maze: &Maze, arena: &Arena, rim: f64, wall_width: f64, opacity: Alpha) {
    set(ctx, Board::DOOR.with_alpha(opacity.as_f64()));
    ctx.set_line_width(wall_width * 0.8);
    ctx.set_line_cap(LineCap::Round);
    for edge in maze.edges() {
        if edge.kind != EdgeKind::House {
            continue;
        }
        let outer = maze.node(if maze.node(edge.a).ring.is_house() { edge.b } else { edge.a });
        let theta = arena.spoke_angle(outer.spoke).as_f64();
        let gap = 0.5 / arena.spokes().0.max(1) as f64 * 2.0 * PI;
        ctx.arc(arena.center().x, arena.center().y, rim, theta - gap, theta + gap);
        ctx.stroke().ok();
    }
}

/// The portal markers - paired chevron accents on the outer rim so
/// the teleport ends read as siblings. The generator emits portals
/// in pairs, so each consecutive pair wears one brand color.
fn paint_portals(ctx: &Context, maze: &Maze, arena: &Arena, wall_width: f64, opacity: Alpha) {
    let colors = [
        crate::palette::smearor(AccentColor::Malachite),
        crate::palette::smearor(AccentColor::Chartreuse),
    ];
    ctx.set_line_width(wall_width * 0.7);
    ctx.set_line_cap(LineCap::Round);
    let portals: Vec<&Edge> = maze.edges().iter().filter(|edge| edge.kind == EdgeKind::Portal).collect();
    for (pair, endpoints) in portals.chunks(2).enumerate() {
        set(ctx, colors[pair % colors.len()].with_alpha(opacity.as_f64() * 0.85));
        for node_id in endpoints.iter().flat_map(|edge| [edge.a, edge.b]) {
            let node = maze.node(node_id);
            let pos = arena.node_position(node);
            let theta = arena.spoke_angle(node.spoke).as_f64();
            // A tick just outside the rim at the portal node's angle.
            let outer = Vec2::<Pixels>::new(pos.x + theta.cos() * wall_width * 1.6, pos.y + theta.sin() * wall_width * 1.6);
            ctx.move_to(pos.x, pos.y);
            ctx.line_to(outer.x, outer.y);
        }
        ctx.stroke().ok();
    }
}

/// Appends one wall bar's filled footprint - a round-ended bar
/// across the corridor: radial at a closed arc's midpoint,
/// tangential at a closed radial's midpoint. `half_len` is the
/// bar's half span along the crossing direction, `half_w` its half
/// width. The caller fills the batched path once - filled shapes
/// merge, so touching walls become one silhouette and never stack
/// their alpha.
fn wall_footprint(ctx: &Context, maze: &Maze, arena: &Arena, edge: &Edge, half_len: f64, half_w: f64) {
    let center = arena.center();
    let mid = arena.edge_position(maze, edge.id, Fraction::HALF);
    let theta = (mid.y - center.y).atan2(mid.x - center.x);
    let r = (mid - center).magnitude_f64();
    let polar = |radius: f64, angle: f64| center + Vec2::<Pixels>::from_polar(radius, smearor_commons_geometry::RotationRad::new(angle));
    ctx.new_sub_path();
    match edge.kind {
        EdgeKind::Arc => {
            // A radial polar-rect: the sides ride the spoke
            // direction, the round caps sit on the ring circle.
            let d = half_w / r;
            let (inner, outer) = (r - half_len, r + half_len);
            let from = polar(inner, theta - d);
            ctx.move_to(from.x, from.y);
            let to = polar(outer, theta - d);
            ctx.line_to(to.x, to.y);
            ctx.arc(center.x, center.y, outer, theta - d, theta + d);
            let back = polar(inner, theta + d);
            ctx.line_to(back.x, back.y);
            ctx.arc_negative(center.x, center.y, inner, theta + d, theta - d);
            ctx.close_path();
            for end in [inner, outer] {
                let cap = polar(end, theta);
                ctx.new_sub_path();
                ctx.arc(cap.x, cap.y, half_w, 0.0, 2.0 * PI);
            }
        }
        EdgeKind::Radial => {
            // A tangential annulus sector across the spoke lane.
            let h = half_len / r.max(1.0);
            let (inner, outer) = (r - half_w, r + half_w);
            ctx.arc(center.x, center.y, outer, theta - h, theta + h);
            ctx.arc_negative(center.x, center.y, inner, theta + h, theta - h);
            ctx.close_path();
            for end in [theta - h, theta + h] {
                let cap = polar(r, end);
                ctx.new_sub_path();
                ctx.arc(cap.x, cap.y, half_w, 0.0, 2.0 * PI);
            }
        }
        _ => {}
    }
}

/// `set_source_rgba` on a [`Color`].
fn set(ctx: &Context, color: Color<f64>) {
    ctx.set_source_rgba(color.r, color.g, color.b, color.a);
}

/// Strokes one edge's center line - arcs ride their ring circle,
/// radials and house edges are straight, portals are skipped
/// (their markers carry the visual).
fn stroke_edge(ctx: &Context, maze: &Maze, arena: &Arena, edge: &Edge) {
    let a = maze.node(edge.a);
    let b = maze.node(edge.b);
    match edge.kind {
        EdgeKind::Arc => {
            let radius = arena.ring_radius(a.ring).as_f64();
            let theta_a = arena.spoke_angle(a.spoke).as_f64();
            let theta_b = arena.spoke_angle(b.spoke).as_f64();
            // The short way around: the wrap edge spans spokes-1 ->
            // 0, so sweep negative when b wrapped to 0.
            let forward = b.spoke.0 == (a.spoke.0 + 1) % arena.spokes().0.max(1);
            if forward {
                ctx.arc(arena.center().x, arena.center().y, radius, theta_a, theta_b);
            } else {
                ctx.arc_negative(arena.center().x, arena.center().y, radius, theta_a, theta_b);
            }
            ctx.stroke().ok();
        }
        EdgeKind::Portal => {}
        _ => {
            let pa = arena.node_position(a);
            let pb = arena.node_position(b);
            ctx.move_to(pa.x, pa.y);
            ctx.line_to(pb.x, pb.y);
            ctx.stroke().ok();
        }
    }
}
