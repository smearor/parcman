//! Cairo path snippets - the wedge and the annulus the painters
//! replay on the live context.

use cairo::Context;
use parcman_model::Arena;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;
use std::f64::consts::PI;

/// The wedge `a0..a1` around `center` - an arc plus the lines back
/// to the center, as one closed path (pacman's mouth and the lives'
/// icons share this shape).
pub(crate) fn sector_path(ctx: &Context, center: Vec2<Pixels>, radius: f64, a0: f64, a1: f64) {
    ctx.move_to(center.x, center.y);
    ctx.arc(center.x, center.y, radius, a0, a1);
    ctx.close_path();
}

/// The ghost house's annulus - `(inner, outer)` radius: a ring
/// band inside the first corridor ring, doubling as the stage the
/// curved texts and the phase tint paint on. The outer rim keeps a
/// wall-like gap to ring one, so the house does not glue itself to
/// the labyrinth.
pub(crate) fn house_band(arena: &Arena) -> (f64, f64) {
    let house = arena.house_radius().as_f64();
    let corridor = arena.corridor().as_f64();
    (house - corridor * 0.55, house - corridor * 0.25)
}

/// The annulus' donut as one even-odd path - set the fill rule to
/// `EvenOdd` before filling.
pub(crate) fn annulus_path(ctx: &Context, center: Vec2<Pixels>, inner: f64, outer: f64) {
    ctx.arc(center.x, center.y, outer, 0.0, 2.0 * PI);
    ctx.new_sub_path();
    ctx.arc(center.x, center.y, inner, 0.0, 2.0 * PI);
}
