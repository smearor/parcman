//! Text on the shared target - glyph outlines via `text_path`, so
//! the overlay renders the same Metropolis glyphs the card widgets
//! resolve.

use crate::nodes::text_ring::TextRing;
use crate::palette::Board;
use cairo::Context;
use cairo::FontSlant;
use cairo::FontWeight;
use cairo::LineJoin;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use std::f64::consts::FRAC_PI_2;

/// The toy font `family` at `size` and `weight` on `ctx` - every
/// text painter and the advance measuring share this selection.
fn select_family(ctx: &Context, size: Distance<Pixels>, family: &str, weight: FontWeight) {
    ctx.select_font_face(family, FontSlant::Normal, weight);
    ctx.set_font_size(size.as_f64());
}

/// The Sniglet toy font at `size` on `ctx` - every text painter
/// and the advance measuring share this selection.
pub(crate) fn select_font(ctx: &Context, size: Distance<Pixels>) {
    select_family(ctx, size, "Sniglet", FontWeight::Bold);
}

/// `text`'s glyph outlines centered on the current point - the
/// extents centering mirrors cairo's toy API. The font must be
/// selected already.
fn glyph_path(ctx: &Context, text: &str) {
    if let Ok(extents) = ctx.text_extents(text) {
        ctx.move_to(-(extents.x_bearing() + extents.width() / 2.0), -(extents.y_bearing() + extents.height() / 2.0));
        ctx.text_path(text);
    }
}

/// `text`'s horizontal advance on `ctx` - the font must be
/// selected already; the wordmark's segments lay out by it.
pub(crate) fn text_advance(ctx: &Context, text: &str) -> f64 {
    ctx.text_extents(text).map(|extents| extents.x_advance()).unwrap_or(0.0)
}

/// `text` curved along `ring`'s circle - coin-rim style: every
/// letter stands tangent to the ring with its top pointing outward,
/// so a table side always reads the stretch nearest to it upright.
/// `color_at` picks each character's ink (the wordmark's `ARC`).
pub(crate) fn append_curved_text(
    target: &mut CairoTarget,
    text: &str,
    ring: TextRing,
    size: Distance<Pixels>,
    alpha: f64,
    color_at: impl Fn(usize) -> Color<f64>,
) {
    curved_text(target, text, ring, size, alpha, ("Sniglet", FontWeight::Bold), (color_at, |_| 1.0));
}

/// `append_curved_text` in `family` (regular weight) instead of
/// Sniglet - the title screen's rings ride on it. `glyph_at` pairs
/// each character's ink with its size factor (the wordmark's ARC
/// pulses).
pub(crate) fn append_curved_text_in(
    target: &mut CairoTarget,
    text: &str,
    ring: TextRing,
    size: Distance<Pixels>,
    alpha: f64,
    family: &str,
    glyph_at: (impl Fn(usize) -> Color<f64>, impl Fn(usize) -> f64),
) {
    curved_text(target, text, ring, size, alpha, (family, FontWeight::Normal), glyph_at);
}

/// The shared body of the curved-text painters.
fn curved_text(
    target: &mut CairoTarget,
    text: &str,
    ring: TextRing,
    size: Distance<Pixels>,
    alpha: f64,
    face: (&str, FontWeight),
    glyph_at: (impl Fn(usize) -> Color<f64>, impl Fn(usize) -> f64),
) {
    let (color_at, size_at) = &glyph_at;
    let TextRing { center, radius, at } = ring;
    let spacing = size.as_f64() * 0.08;
    let chars: Vec<String> = text.chars().map(|ch| ch.to_string()).collect();
    if chars.is_empty() {
        return;
    }
    let ctx = target.context();
    select_family(ctx, size, face.0, face.1);
    ctx.set_line_join(LineJoin::Round);
    ctx.set_line_width(size.as_f64() * 0.09);
    let advances: Vec<f64> = chars.iter().map(|ch| text_advance(ctx, ch)).collect();
    let total: f64 = advances.iter().sum::<f64>() + spacing * (chars.len() - 1) as f64;
    let mut cursor = at - total / (2.0 * radius);
    for (index, (ch, advance)) in chars.iter().zip(&advances).enumerate() {
        let angle = cursor + advance / (2.0 * radius);
        let pos = center + Vec2::<Pixels>::from_polar(radius, RotationRad::new(angle));
        ctx.save().ok();
        ctx.translate(pos.x, pos.y);
        ctx.rotate(angle + FRAC_PI_2);
        ctx.set_font_size(size.as_f64() * size_at(index));
        glyph_path(ctx, ch);
        Board::BACKDROP.apply_alpha(ctx, Alpha::new(alpha * 0.9));
        ctx.stroke_preserve().ok();
        color_at(index).apply_alpha(ctx, Alpha::new(alpha));
        ctx.fill().ok();
        ctx.restore().ok();
        cursor += (advance + spacing) / radius;
    }
}

/// `text` as a straight label centered on `position`, rotated by
/// `angle` - the demo's trailing scoreboard rides on it.
pub(crate) fn append_label(
    target: &mut CairoTarget,
    text: &str,
    position: Vec2<Pixels>,
    angle: RotationRad,
    size: Distance<Pixels>,
    alpha: f64,
    color: Color<f64>,
) {
    let ctx = target.context();
    select_font(ctx, size);
    ctx.set_line_join(LineJoin::Round);
    ctx.set_line_width(size.as_f64() * 0.09);
    ctx.save().ok();
    ctx.translate(position.x, position.y);
    ctx.rotate(angle.as_f64());
    glyph_path(ctx, text);
    Board::BACKDROP.apply_alpha(ctx, Alpha::new(alpha * 0.9));
    ctx.stroke_preserve().ok();
    color.apply_alpha(ctx, Alpha::new(alpha));
    ctx.fill().ok();
    ctx.restore().ok();
}
