//! The dot field and the energizers - cairo-drawn discs recorded
//! on the overlay's shared [`CairoTarget`].

use crate::nodes::Stashed;
use crate::palette::Board;
use parcman_model::AccentColor;
use smearor_commons_color::Alpha;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::DrawPrimitiveOps;
use smearor_commons_drawing::FillCircle;
use smearor_commons_drawing::StrokeCircle;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;

/// All armed energizer positions in board space.
fn energizer_positions(stashed: &Stashed) -> impl Iterator<Item = Vec2<Pixels>> + '_ {
    stashed
        .snapshot
        .energizers
        .iter()
        .filter(|(_, armed)| *armed)
        .map(|(node, _)| stashed.arena.node_position(stashed.maze.node(*node)))
}

/// Appends all uneaten dots - each `FillCircle` records on the
/// shared context, so the whole field stays inside one cairo node.
pub(crate) fn append_dots(target: &mut CairoTarget, stashed: &Stashed) {
    let corridor = stashed.arena.corridor().as_f64();
    let dot_radius = (corridor * 0.07).max(2.0);
    for (index, pos) in stashed.dots.iter().enumerate() {
        let word = index / 64;
        let bit = index % 64;
        if stashed.snapshot.dot_mask.get(word).is_some_and(|w| w & (1u64 << bit) != 0) {
            target
                .fill_circle(FillCircle::new(Circle::new(*pos, dot_radius), Board::DOT, Alpha::OPAQUE))
                .ok();
        }
    }
}

/// The armed energizers - pulsing discs that shrink as the cycle
/// breathes, each with a faint halo ring showing their charge.
pub(crate) fn append_energizers(target: &mut CairoTarget, stashed: &Stashed) {
    let corridor = stashed.arena.corridor().as_f64();
    let pulse = 0.75 + 0.25 * (stashed.snapshot.anim.as_secs_f64() * 4.0).sin().abs();
    let radius = Distance::<Pixels>::new(corridor * 0.16 * pulse).as_f64();
    let halo_line = Pixels::new((corridor * 0.04).max(1.5) as f32);
    for pos in energizer_positions(stashed) {
        target
            .fill_circle(FillCircle::new(Circle::new(pos, radius), Board::ENERGIZER, Alpha::OPAQUE))
            .ok();
        target
            .stroke_circle(StrokeCircle::new(Circle::new(pos, radius * 1.5), Board::ENERGIZER, halo_line, Alpha::new(0.5)))
            .ok();
    }
}

/// The intermission's hunted pill - a bright pulsing disc the demo
/// pacman races towards, ringed as the chase target.
pub(crate) fn append_demo_pill(target: &mut CairoTarget, stashed: &Stashed) {
    let Some(pos) = stashed.snapshot.demo_pill else { return };
    let corridor = stashed.arena.corridor().as_f64();
    let pulse = 0.8 + 0.2 * (stashed.snapshot.anim.as_secs_f64() * 6.0).sin().abs();
    let radius = corridor * 0.18 * pulse;
    let halo_line = Pixels::new((corridor * 0.04).max(1.5) as f32);
    let pill = crate::palette::smearor(AccentColor::SelectiveYellow);
    target.fill_circle(FillCircle::new(Circle::new(pos, radius), pill, Alpha::OPAQUE)).ok();
    target
        .stroke_circle(StrokeCircle::new(Circle::new(pos, radius * 1.7), pill, halo_line, Alpha::new(0.5)))
        .ok();
}
