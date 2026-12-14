//! The versus players' rim pads - each ghost player's steering
//! marker: a mini ghost silhouette in the kind's accent standing
//! radially on the board's rim, hem toward the center like the
//! hunters themselves. Dragging it off its seat bends the ghost's
//! direction; a benched pad grays out.

use crate::nodes::Stashed;
use crate::nodes::ghost::ghost_path;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::DrawPrimitiveOps;
use smearor_commons_drawing::StrokeCircle;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Pixels;
use std::f64::consts::FRAC_PI_2;

/// The versus pads' overlay: every claimed seat shows its rest
/// ring plus the puck riding the finger's displacement.
pub(crate) fn append_pads(target: &mut CairoTarget, stashed: &Stashed) {
    let ctx = target.context().clone();
    for pad in &stashed.snapshot.pads {
        let r = pad.radius.as_f64();
        let accent = crate::palette::smearor(pad.kind.accent());
        let alpha = if pad.active { 1.0 } else { 0.25 };
        // The rest seat: a faint ring the puck snaps back into.
        target
            .stroke_circle(StrokeCircle::new(Circle::new(pad.center, r), accent, Pixels::new((r * 0.14) as f32), alpha * 0.4))
            .ok();
        // The puck: the ghost's own silhouette - zigzag hem toward
        // the board's heart, dome outward - sliding off its seat
        // while the player leans on it.
        let puck = pad.center + pad.offset;
        let outward = (pad.center - stashed.arena.center()).direction();
        ctx.save().ok();
        ctx.translate(puck.x, puck.y);
        ctx.rotate(outward.as_f64() + FRAC_PI_2);
        ghost_path(&ctx, r);
        accent.apply_alpha(&ctx, alpha * 0.9);
        ctx.fill().ok();
        ctx.restore().ok();
    }
}
