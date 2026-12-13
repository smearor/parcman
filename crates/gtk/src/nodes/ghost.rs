//! The ghosts - the classic dome-and-skirt silhouette in the kind's
//! accent, eyes looking along the heading; frightened turns arcade
//! blue, eaten rides home as bare eyes.

use crate::palette::Board;
use parcman_engine::GhostPose;
use parcman_model::AccentColor;
use parcman_model::GhostKind;
use parcman_model::GhostMode;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::DrawPrimitiveOps;
use smearor_commons_drawing::FillCircle;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;
use std::f64::consts::PI;
use std::time::Duration;

/// The skirt's hem scallop count.
const HEM_BUMPS: usize = 4;

/// The frightened expiry warning: flash when less than this time
/// remains.
const FLASH_TAIL: Duration = Duration::from_millis(1700);

/// The hair's wobble amplitude in radians - the icon set's
/// `hair-wobble` sways about ±3°.
const HAIR_WOBBLE: f64 = 0.055;

/// The hair's wobble frequency - one sway cycle every ~1.1 s like
/// the icon's animation.
const HAIR_WOBBLE_RATE: f64 = 5.7;

/// The troll hair the icon set's ghosts wear - three layered
/// paths (body, highlight, base shadow) drawn on the dome's top.
/// Coordinates mirror `assets/ghosts/*-animated.svg`, normalized
/// for a 150-unit body radius with the hair base at (256, 148).
fn hair_path(ctx: &cairo::Context) {
    ctx.move_to(201.0, 148.0);
    ctx.curve_to(178.0, 113.0, 181.0, 73.0, 201.0, 46.0);
    ctx.curve_to(204.0, 63.0, 212.0, 70.0, 218.0, 60.0);
    ctx.curve_to(218.0, 36.0, 234.0, 13.0, 252.0, 0.0);
    ctx.curve_to(250.0, 23.0, 260.0, 34.0, 268.0, 24.0);
    ctx.curve_to(278.0, 10.0, 294.0, 6.0, 302.0, 23.0);
    ctx.curve_to(294.0, 42.0, 302.0, 53.0, 312.0, 46.0);
    ctx.curve_to(321.0, 66.0, 314.0, 106.0, 291.0, 143.0);
    ctx.close_path();
}

/// The hair's inner highlight strand - the white 28% overlay.
fn hair_highlight(ctx: &cairo::Context) {
    ctx.move_to(221.0, 140.0);
    ctx.curve_to(211.0, 103.0, 218.0, 63.0, 240.0, 30.0);
    ctx.curve_to(238.0, 53.0, 246.0, 63.0, 254.0, 53.0);
    ctx.curve_to(262.0, 36.0, 276.0, 33.0, 281.0, 48.0);
    ctx.curve_to(272.0, 73.0, 274.0, 106.0, 266.0, 136.0);
    ctx.close_path();
}

/// The hair's base shadow where it meets the dome - a 16% ink
/// sliver (the SVG's quadratic curves are cubics here).
fn hair_shadow(ctx: &cairo::Context) {
    ctx.move_to(198.0, 146.0);
    ctx.curve_to(230.0, 130.7, 262.0, 128.7, 294.0, 140.0);
    ctx.curve_to(262.0, 148.7, 230.0, 150.7, 198.0, 146.0);
    ctx.close_path();
}

/// The hair's accent - a contrast to the body: CelestialBlue on
/// pink Blinky, MexicanPink on every other kind.
fn hair_color(kind: GhostKind) -> Color<f64> {
    let accent = match kind {
        GhostKind::Blinky => AccentColor::CelestialBlue,
        _ => AccentColor::MexicanPink,
    };
    crate::palette::smearor(accent)
}

/// The ghost silhouette centered on the origin, `r` body radius:
/// dome arc over the top, straight sides, a zigzag hem - the arcade
/// ghost in one closed path.
fn ghost_path(ctx: &cairo::Context, r: f64) {
    let dome_top = -0.25 * r;
    let hem = 0.95 * r;
    ctx.move_to(-r, hem);
    ctx.line_to(-r, dome_top);
    ctx.arc(0.0, dome_top, r, PI, 0.0);
    ctx.line_to(r, hem);
    // The zigzag hem back to the start, right to left.
    for i in (0..=HEM_BUMPS * 2).rev() {
        let x = -r + (i as f64 / (HEM_BUMPS * 2) as f64) * 2.0 * r;
        let y = if i % 2 == 0 { hem } else { hem - 0.28 * r };
        ctx.line_to(x, y);
    }
    ctx.close_path();
}

/// A ghost's body color - the kind's accent normally, the arcade
/// blues while frightened (flashing pale near expiry).
fn body_color(pose: &GhostPose) -> Color<f64> {
    match pose.mode {
        GhostMode::Frightened => {
            let flashing = pose.frightened_left < FLASH_TAIL && (pose.frightened_left.as_secs_f64() * 8.0).fract() > 0.5;
            if flashing { Board::FRIGHTENED_FLASH } else { Board::FRIGHTENED }
        }
        _ => crate::palette::smearor(pose.kind.accent()),
    }
}

/// The eye offset - two white ovals ahead of the body center,
/// pupils pushed further along the heading.
fn eye_centers(pos: Vec2<Pixels>, heading: f64, r: f64) -> (Vec2<Pixels>, Vec2<Pixels>) {
    // Eyes sit side-by-side perpendicular to the heading, biased
    // toward it.
    let forward = Vec2::new(heading.cos(), heading.sin());
    let side = Vec2::new(-heading.sin(), heading.cos());
    let base = pos + forward * (r * 0.18);
    (base + side * (r * 0.42), base - side * (r * 0.42))
}

/// Appends one ghost: eyes only while `Eaten` or dimmed inside the
/// house; the silhouette plus eyes otherwise, the troll hair on
/// top when the config's pick wears it.
pub(crate) fn append_ghost(target: &mut CairoTarget, pose: &GhostPose, anim: f64, hair: bool) {
    let r = pose.radius.as_f64();
    let heading = pose.heading.as_f64();
    let alpha = pose.alpha * if pose.in_house { 0.55 } else { 1.0 };
    let (left, right) = eye_centers(pose.position, heading, r);
    if pose.mode != GhostMode::Eaten {
        let ctx = target.context();
        ctx.save().ok();
        ctx.translate(pose.position.x, pose.position.y);
        ghost_path(ctx, r);
        body_color(pose).apply_alpha(ctx, alpha);
        ctx.fill().ok();
        ctx.restore().ok();
        if hair {
            append_hair(target, pose, r, anim, alpha);
        }
    }
    // The eyes: whites plus pupils pushed along the heading - eaten
    // ghosts are bare eyes hurrying home.
    let pupil_shift = Vec2::new(heading.cos(), heading.sin()) * (r * 0.14);
    for eye in [left, right] {
        append_oval(target, eye, r * 0.26, r * 0.34, heading, Board::EYE_WHITE, alpha);
        append_oval(target, eye + pupil_shift, r * 0.12, r * 0.17, heading, Board::EYE_INK, alpha);
    }
}

/// The troll hair on the dome's top, wobbling like the icon's -
/// each kind sways on its own phase so the pack does not move in
/// lockstep.
fn append_hair(target: &mut CairoTarget, pose: &GhostPose, r: f64, anim: f64, alpha: Alpha) {
    let ctx = target.context();
    ctx.save().ok();
    // The hair base sits on the dome's top at -1.25r from the
    // body center; paths are authored for a 150-unit radius.
    ctx.translate(pose.position.x, pose.position.y - 1.25 * r);
    let wobble = (anim * HAIR_WOBBLE_RATE + pose.kind.index() as f64 * 1.3).sin() * HAIR_WOBBLE;
    ctx.rotate(wobble);
    ctx.scale(r / 150.0, r / 150.0);
    ctx.translate(-256.0, -148.0);
    hair_path(ctx);
    hair_color(pose.kind).apply_alpha(ctx, alpha);
    ctx.fill().ok();
    hair_highlight(ctx);
    Board::EYE_WHITE.apply_alpha(ctx, alpha * 0.28);
    ctx.fill().ok();
    hair_shadow(ctx);
    Color::<f64>::new(0.0, 0.0, 0.0).apply_alpha(ctx, alpha * 0.16);
    ctx.fill().ok();
    ctx.restore().ok();
}

/// An ellipse (an oval eye) - a unit `FillCircle` under a scaled
/// context.
fn append_oval(target: &mut CairoTarget, center: Vec2<Pixels>, rx: f64, ry: f64, angle: f64, color: Color<f64>, alpha: Alpha) {
    let ctx = target.context().clone();
    ctx.save().ok();
    ctx.translate(center.x, center.y);
    ctx.rotate(angle);
    ctx.scale(rx, ry);
    target
        .fill_circle(FillCircle::new(Circle::new(Vec2::<Pixels>::new(0.0, 0.0), 1.0), color, alpha))
        .ok();
    ctx.restore().ok();
}
