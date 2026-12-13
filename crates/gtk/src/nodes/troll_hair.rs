//! The troll hair - the brand's mascot hairstyle the icon set's
//! pacman and ghosts wear. Pacman grows it on his head's top, the
//! ghosts on their domes; both painters share these paths and the
//! swaying wobble.

use crate::nodes::TrollHairSpec;
use crate::palette::Board;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::DrawPrimitiveOps;
use smearor_commons_drawing::FillBezier;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use std::f64::consts::FRAC_PI_2;

/// The hair's wobble amplitude - the icon set's `hair-wobble`
/// sways about ±3°.
const HAIR_WOBBLE: RotationRad = RotationRad::new(0.055);

/// The hair's wobble rate in radians per second - one sway cycle
/// every ~1.1 s like the icon's animation.
const HAIR_WOBBLE_RATE: f64 = 5.7;

/// The idle sway fraction - a parked actor's hair still breathes
/// a little instead of freezing dead.
const HAIR_SWAY_IDLE: f64 = 0.15;

/// The hair's lean at full wind - the trail sweeps ~55° back
/// against the travel direction.
const HAIR_LEAN: f64 = 0.95;

/// The pivot the hair sits on and wobbles around - the strands are
/// authored for a 150-unit body radius with the base at (256, 148).
const HAIR_BASE: Vec2<f64> = Vec2::new(256.0, 148.0);

/// The hair strand itself - cubic bezier control/end points from
/// the icon's path, starting at (201, 148).
const HAIR_CURVES: &[[f64; 6]] = &[
    [178.0, 113.0, 181.0, 73.0, 201.0, 46.0],
    [204.0, 63.0, 212.0, 70.0, 218.0, 60.0],
    [218.0, 36.0, 234.0, 13.0, 252.0, 0.0],
    [250.0, 23.0, 260.0, 34.0, 268.0, 24.0],
    [278.0, 10.0, 294.0, 6.0, 302.0, 23.0],
    [294.0, 42.0, 302.0, 53.0, 312.0, 46.0],
    [321.0, 66.0, 314.0, 106.0, 291.0, 143.0],
];
const HAIR_START: Vec2<f64> = Vec2::new(201.0, 148.0);

/// The hair's inner highlight strand - the white 28% overlay.
const HIGHLIGHT_START: Vec2<f64> = Vec2::new(221.0, 140.0);
const HIGHLIGHT_CURVES: &[[f64; 6]] = &[
    [211.0, 103.0, 218.0, 63.0, 240.0, 30.0],
    [238.0, 53.0, 246.0, 63.0, 254.0, 53.0],
    [262.0, 36.0, 276.0, 33.0, 281.0, 48.0],
    [272.0, 73.0, 274.0, 106.0, 266.0, 136.0],
];

/// The hair's base shadow where it meets the dome - a 16% ink
/// sliver (the SVG's quadratic curves are cubics here).
const SHADOW_START: Vec2<f64> = Vec2::new(198.0, 146.0);
const SHADOW_CURVES: &[[f64; 6]] = &[[230.0, 130.7, 262.0, 128.7, 294.0, 140.0], [262.0, 148.7, 230.0, 150.7, 198.0, 146.0]];

/// The troll hair per `spec` - the strand sits on the dome or
/// head top, crown pointing along `up`. The smoothed travel
/// `wind` sweeps it back against the motion and scales the sway
/// (parked actors droop); `phase` offsets the wobble so the
/// actors do not move in lockstep.
pub(crate) fn append_troll_hair(target: &mut CairoTarget, spec: &TrollHairSpec) {
    let speed = spec.wind.magnitude_f64().min(1.0);
    let sway = HAIR_SWAY_IDLE + (1.0 - HAIR_SWAY_IDLE) * speed;
    let wobble = HAIR_WOBBLE * sway * (spec.anim.as_secs_f64() * HAIR_WOBBLE_RATE + spec.phase.as_f64()).sin();
    // The hair is authored pointing screen-up: turn it onto the
    // actor's `up`, then lean it off toward the trailing wind.
    let upright = spec.up.direction().as_f64() + FRAC_PI_2;
    let offset = (spec.up.y * spec.wind.x - spec.up.x * spec.wind.y).atan2(-(spec.up.x * spec.wind.x + spec.up.y * spec.wind.y));
    let lean = RotationRad::new(offset * speed * HAIR_LEAN);
    let angle = RotationRad::new(upright + lean.as_f64() + wobble.as_f64());
    let scale = spec.r.as_f64() / 150.0;
    let to_world = |p: Vec2<f64>| {
        let local = (p - HAIR_BASE).rotated(angle) * scale;
        Vec2::<Pixels>::new(spec.base.x + local.x, spec.base.y + local.y)
    };
    fill_strand(target, HAIR_START, HAIR_CURVES, &to_world, spec.color, spec.alpha);
    fill_strand(target, HIGHLIGHT_START, HIGHLIGHT_CURVES, &to_world, Board::EYE_WHITE, spec.alpha * 0.28);
    fill_strand(target, SHADOW_START, SHADOW_CURVES, &to_world, Color::<f64>::BLACK, spec.alpha * 0.16);
}

/// The `curves` strand mapped to world space and filled - the
/// backend keeps the bezier fidelity where it can.
fn fill_strand(target: &mut CairoTarget, start: Vec2<f64>, curves: &[[f64; 6]], to_world: &dyn Fn(Vec2<f64>) -> Vec2<Pixels>, color: Color<f64>, alpha: Alpha) {
    let segments = curves
        .iter()
        .map(|&[x1, y1, x2, y2, x3, y3]| vec![to_world(Vec2::new(x1, y1)), to_world(Vec2::new(x2, y2)), to_world(Vec2::new(x3, y3))])
        .collect();
    target.fill_bezier(FillBezier::new(to_world(start), segments, color, alpha)).ok();
}
