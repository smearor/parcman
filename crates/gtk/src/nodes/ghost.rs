//! The ghosts - the classic dome-and-skirt silhouette in the kind's
//! accent, eyes looking along the heading; frightened turns arcade
//! blue, eaten rides home as bare eyes.

use crate::palette::Board;
use cairo::Context;
use parcman_engine::GhostPose;
use parcman_model::AccentColor;
use parcman_model::Arena;
use parcman_model::GhostKind;
use parcman_model::GhostMode;
use parcman_model::Maze;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::DrawPrimitiveOps;
use smearor_commons_drawing::FillCircle;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use std::f64::consts::FRAC_PI_2;
use std::f64::consts::PI;
use std::f64::consts::TAU;
use std::time::Duration;

/// The skirt's hem scallop count.
const HEM_BUMPS: usize = 4;

/// The frightened expiry warning: flash when less than this time
/// remains.
const FLASH_TAIL: Duration = Duration::from_millis(1700);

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
/// ghost in one closed path. The versus pads stamp it as their
/// marker too.
pub(crate) fn ghost_path(ctx: &Context, r: f64) {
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
fn eye_centers(pos: Vec2<Pixels>, up: Vec2<Pixels>, r: f64) -> (Vec2<Pixels>, Vec2<Pixels>) {
    // Eyes sit side-by-side perpendicular to the body's up,
    // biased toward it.
    let side = Vec2::new(-up.y, up.x);
    let base = pos + up * (r * 0.18);
    (base + side * (r * 0.42), base - side * (r * 0.42))
}

/// The "up" for a ghost parked in the house's middle - each kind
/// queues up facing its own door, the way it will stream out when
/// released.
fn house_up(kind: GhostKind, arena: &Arena, maze: &Maze) -> Vec2<Pixels> {
    let doors: Vec<_> = maze
        .edges()
        .iter()
        .filter(|edge| edge.is_door())
        .map(|edge| maze.node(if maze.node(edge.a).ring.is_house() { edge.b } else { edge.a }).spoke)
        .collect();
    doors
        .get(kind.index() % doors.len().max(1))
        .map(|&spoke| Vec2::<Pixels>::from_polar(1.0, arena.spoke_angle(spoke)))
        .unwrap_or(Vec2::new(0.0, -1.0))
}

/// Appends one ghost: eyes only while `Eaten` or dimmed inside the
/// house; the silhouette plus eyes otherwise, the troll hair on
/// top when the config's pick wears it. The body stands radially,
/// hem toward the arena's center and dome outward, so the tabletop
/// reads from every side; the pupils still glance along the
/// heading. The killer (the ghost that caught pacman) holds a
/// victory spin while `Dying` runs: it stops with everyone else,
/// blacks out behind a white outline, twirls once and takes its
/// color back before play resumes.
pub(crate) fn append_ghost(target: &mut CairoTarget, pose: &GhostPose, anim: Duration, hair: bool, arena: &Arena, maze: &Maze) {
    let r = pose.radius.as_f64();
    let heading = pose.heading.as_f64();
    let alpha = pose.alpha * if pose.in_house { 0.55 } else { 1.0 };
    // The body's "up" is radially outward - hem toward the center.
    // Ghosts parked in the house's middle line up facing their door.
    let radial = pose.position - arena.center();
    let mut up = if radial.magnitude_f64() > 1e-3 {
        radial / radial.magnitude_f64()
    } else {
        house_up(pose.kind, arena, maze)
    };
    // The killer's celebration rides the dying clock: a beat of
    // shock, one full turn, then the color returns.
    let spin = pose.spin.as_f64();
    if spin > 0.0 {
        let turn = ((spin - 0.15) / 0.55).clamp(0.0, 1.0);
        up = up.rotated(RotationRad::new(turn * TAU));
    }
    let up_angle = up.direction();
    // A held ghost struggles in the grip - it shudders sideways.
    let position = if pose.held {
        let side = Vec2::<Pixels>::new(-up.y, up.x);
        pose.position + side * ((anim.as_secs_f64() * 30.0).sin() * r * 0.09)
    } else {
        pose.position
    };
    let (left, right) = eye_centers(position, up, r);
    if pose.mode != GhostMode::Eaten {
        let ctx = target.context();
        ctx.save().ok();
        ctx.translate(position.x, position.y);
        ctx.rotate(up_angle.as_f64() + FRAC_PI_2);
        ghost_path(ctx, r);
        if spin > 0.0 {
            // Black with a white outline - the killer's funeral
            // tuxedo; the last stretch fades its color back.
            let recover = ((spin - 0.7) / 0.3).clamp(0.0, 1.0);
            Color::<f64>::BLACK.lerp(&body_color(pose), recover).apply_alpha(ctx, alpha);
            ctx.fill_preserve().ok();
            Board::EYE_WHITE.apply_alpha(ctx, alpha * (1.0 - recover));
            ctx.set_line_width(r * 0.12);
            ctx.stroke().ok();
        } else {
            body_color(pose).apply_alpha(ctx, alpha);
            ctx.fill().ok();
        }
        ctx.restore().ok();
        if hair {
            // The hair base sits on the dome's top at 1.25r from
            // the body center; each kind sways on its own phase.
            crate::nodes::troll_hair::append_troll_hair(
                target,
                &crate::nodes::TrollHairSpec {
                    base: position + up * (1.25 * r),
                    r: pose.radius,
                    anim,
                    phase: RotationRad::new(pose.kind.index() as f64 * 1.3),
                    up,
                    wind: pose.wind,
                    color: hair_color(pose.kind),
                    alpha,
                },
            );
        }
    }
    // The eyes: whites plus pupils pushed along the heading - eaten
    // ghosts are bare eyes hurrying home.
    let pupil_shift = Vec2::new(heading.cos(), heading.sin()) * (r * 0.14);
    for eye in [left, right] {
        append_oval(target, eye, Distance::new(r * 0.26), Distance::new(r * 0.34), up_angle, Board::EYE_WHITE, alpha);
        append_oval(target, eye + pupil_shift, Distance::new(r * 0.12), Distance::new(r * 0.17), up_angle, Board::EYE_INK, alpha);
    }
}

/// An ellipse (an oval eye) - a unit `FillCircle` under a scaled
/// context.
fn append_oval(
    target: &mut CairoTarget,
    center: Vec2<Pixels>,
    rx: Distance<Pixels>,
    ry: Distance<Pixels>,
    angle: RotationRad,
    color: Color<f64>,
    alpha: Alpha,
) {
    let ctx = target.context().clone();
    ctx.save().ok();
    ctx.translate(center.x, center.y);
    ctx.rotate(angle.as_f64());
    ctx.scale(rx.as_f64(), ry.as_f64());
    target
        .fill_circle(FillCircle::new(Circle::new(Vec2::<Pixels>::new(0.0, 0.0), 1.0), color, alpha))
        .ok();
    ctx.restore().ok();
}
