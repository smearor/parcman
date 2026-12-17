//! Pacman himself - the mouth wedge rotating with his heading,
//! plus his cute air-hockey face and the level-cleared joy dance.

use crate::nodes::Stashed;
use crate::nodes::paths::sector_path;
use crate::palette::Board;
use parcman_engine::MOUTH_MAX;
use parcman_engine::PacmanPose;
use parcman_model::AccentColor;
use parcman_model::Fraction;
use parcman_model::GamePhase;
use smearor_commons_color::Alpha;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::DrawPrimitiveOps;
use smearor_commons_drawing::FillCircle;
use smearor_commons_drawing::FillPolygon;
use smearor_commons_drawing::StrokeArc;
use smearor_commons_drawing::StrokeCircle;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use std::f64::consts::FRAC_PI_2;
use std::f64::consts::PI;
use std::f64::consts::TAU;

/// The death staging - the wedge unfolds over this share of the
/// `Dying` phase.
const DEATH_UNFOLD: f64 = 0.62;

/// The shockwave's start - a beat of emptiness separates the
/// unfolding from the pop.
const DEATH_POP: f64 = 0.72;

/// Appends pacman - a sector cut out of the disc is the classic
/// look: draw the disc minus the mouth wedge, or equivalently the
/// sector spanning `mouth..2PI-mouth` around the heading. `Dying`
/// plays its own animation in [`append_death`]. `joy` (set when he
/// gulps a ghost) swaps the eye for a satisfied wink and pulses
/// the body.
pub(crate) fn append_pacman(target: &mut CairoTarget, stashed: &Stashed) {
    let pose = stashed.snapshot.pacman;
    if stashed.snapshot.phase == GamePhase::Dying {
        append_death(target, &pose, stashed.snapshot.phase_progress, stashed.snapshot.lives.0);
        return;
    }
    if !pose.alive {
        return;
    }
    // Joy bounces the body a little.
    let radius = pose.radius.as_f64() * (1.0 + 0.12 * pose.joy.as_f64() * (stashed.snapshot.anim.as_secs_f64() * 14.0).sin().abs());
    let openness = pose.mouth;
    if radius <= 0.5 {
        return;
    }
    let heading = pose.heading;
    let half_mouth = RotationRad::new(openness.as_f64() * MOUTH_MAX);
    // Energized he turns predator-pink and grows a maw of teeth.
    let powered = pose.power > Fraction::ZERO;
    let color = crate::palette::smearor(if powered { AccentColor::MexicanPink } else { AccentColor::SelectiveYellow });
    let ctx = target.context();
    sector_path(ctx, pose.position, Distance::new(radius), heading + half_mouth, heading - half_mouth + RotationRad::new(TAU));
    color.apply_alpha(ctx, pose.alpha);
    ctx.fill().ok();
    // A soft glow rim while he is alive.
    if pose.alive {
        target
            .stroke_circle(StrokeCircle::new(
                Circle::new(pose.position, radius),
                Board::ENERGIZER,
                Pixels::new((radius * 0.16) as f32),
                pose.alpha * 0.35,
            ))
            .ok();
        append_face(target, pose.position, radius, heading, pose.joy, pose.alpha);
        if powered {
            append_teeth(target, &pose, radius, half_mouth);
        }
        if stashed.troll_hair {
            // The troll hair sits on his head's top - it turns
            // with him (left of his mouth, icon-consistent) and
            // sways on its own phase beside the ghosts'. While
            // energized it runs cold blue, fading back to pink as
            // the power drains - the hairstyle doubles as the
            // energizer's timer.
            let color = if powered {
                crate::palette::smearor(AccentColor::MexicanPink).lerp(&crate::palette::smearor(AccentColor::CelestialBlue), pose.power.as_f64())
            } else {
                crate::palette::smearor(AccentColor::MexicanPink)
            };
            let up = Vec2::<Pixels>::from_polar(1.0, heading - RotationRad::new(FRAC_PI_2));
            crate::nodes::troll_hair::append_troll_hair(
                target,
                &crate::nodes::TrollHairSpec {
                    base: pose.position + up * radius,
                    r: Distance::new(radius),
                    anim: stashed.snapshot.anim,
                    phase: RotationRad::new(0.6),
                    up,
                    wind: pose.wind,
                    color,
                    alpha: pose.alpha,
                },
            );
        }
    }
}

/// The death animation in three acts: the wedge unfolds into a
/// full circle - he bites himself away - then a beat of nothing,
/// then a shockwave ring pops where he stood while his spare
/// lives bloom out on an orbit.
fn append_death(target: &mut CairoTarget, pose: &PacmanPose, progress: Fraction, lives: u8) {
    let t = progress.as_f64();
    if t < DEATH_UNFOLD {
        let half_mouth = RotationRad::new(t / DEATH_UNFOLD * PI);
        let ctx = target.context();
        sector_path(ctx, pose.position, pose.radius, pose.heading + half_mouth, pose.heading - half_mouth + RotationRad::new(TAU));
        crate::palette::smearor(AccentColor::SelectiveYellow).apply_alpha(ctx, pose.alpha);
        ctx.fill().ok();
    } else if t >= DEATH_POP {
        let s = ((t - DEATH_POP) / (1.0 - DEATH_POP)).clamp(0.0, 1.0);
        target
            .stroke_circle(StrokeCircle::new(
                Circle::new(pose.position, pose.radius.as_f64() * (0.25 + 1.4 * s)),
                crate::palette::smearor(AccentColor::SelectiveYellow),
                Pixels::new((pose.radius.as_f64() * 0.10) as f32),
                pose.alpha * (1.0 - s),
            ))
            .ok();
        // The spare lives burst out with the pop, then keep
        // orbiting until the respawn.
        let bloom = ((t - DEATH_POP) / 0.15).clamp(0.0, 1.0);
        append_lives_ring(target, pose, lives, bloom, t * 1.5);
    }
}

/// The spare lives' death-scene: one small pacman per life left on
/// a slowly orbiting ring around where he died, every chip's mouth
/// turned inward - the radial arrangement reads the count the same
/// from every side of the table, no top or bottom needed.
fn append_lives_ring(target: &mut CairoTarget, pose: &PacmanPose, lives: u8, bloom: f64, drift: f64) {
    if lives == 0 {
        return;
    }
    let ring = pose.radius.as_f64() * (0.5 + 2.1 * bloom);
    let mini = Distance::new(pose.radius.as_f64() * 0.36);
    let color = crate::palette::smearor(AccentColor::SelectiveYellow);
    let ctx = target.context();
    for index in 0..lives {
        let angle = f64::from(index) / f64::from(lives) * TAU + drift;
        let at = pose.position + Vec2::<Pixels>::from_polar(ring, RotationRad::new(angle));
        let mouth = RotationRad::new(angle + PI);
        sector_path(ctx, at, mini, mouth + RotationRad::new(0.5), mouth - RotationRad::new(0.5) + RotationRad::new(TAU));
        color.apply_alpha(ctx, pose.alpha * bloom);
        ctx.fill().ok();
    }
}

/// The energized maw's teeth - white fangs lining both lips of
/// the mouth wedge, shrinking back in as the jaw closes.
fn append_teeth(target: &mut CairoTarget, pose: &PacmanPose, radius: f64, half_mouth: RotationRad) {
    let length = radius * 0.16 * pose.mouth.as_f64();
    let half = radius * 0.075;
    for lip in [-1.0, 1.0] {
        let edge = pose.heading + half_mouth * Fraction::new(lip);
        // The upper lip's fangs tilt clockwise into the wedge, the
        // lower lip's counter-clockwise.
        let inward = Vec2::<Pixels>::from_polar(1.0, edge - RotationRad::new(FRAC_PI_2 * lip));
        for distance in [0.55, 0.82] {
            let along = radius * distance;
            let base_a = pose.position + Vec2::<Pixels>::from_polar(along - half, edge);
            let base_b = pose.position + Vec2::<Pixels>::from_polar(along + half, edge);
            let apex = pose.position + Vec2::<Pixels>::from_polar(along, edge) + inward * length;
            target
                .fill_polygon(FillPolygon::new(Polygon::from(vec![base_a, apex, base_b]), Board::EYE_WHITE, pose.alpha))
                .ok();
        }
    }
}

/// Pacman's joy dance - the level-cleared reward: he takes the
/// house stage's center, spins happily, laughs wide and bounces,
/// cute face on.
pub(crate) fn append_joy(target: &mut CairoTarget, stashed: &Stashed) {
    let arena = &stashed.arena;
    let (inner, _outer) = crate::nodes::paths::house_band(arena);
    let anim = stashed.snapshot.anim;
    let center = arena.center();
    // Two cheerful pirouettes over the five seconds, bobbing while
    // he laughs.
    let radius = inner * 0.72 * (1.0 + 0.12 * (anim.as_secs_f64() * 9.0).sin().abs());
    let heading = RotationRad::new(anim.as_secs_f64() * 2.6);
    let openness = Fraction::new(0.55 + 0.4 * (anim.as_secs_f64() * 6.0).sin().abs());
    let half_mouth = RotationRad::new(openness.as_f64() * MOUTH_MAX);
    let color = crate::palette::smearor(AccentColor::SelectiveYellow);
    let ctx = target.context();
    sector_path(ctx, center, radius, heading + half_mouth, heading - half_mouth + RotationRad::new(TAU));
    color.apply_rgba(ctx);
    ctx.fill().ok();
    append_face(target, center, radius.as_f64(), heading, Fraction::ONE, Alpha::OPAQUE);
    if stashed.troll_hair {
        // The celebration keeps the hair - it stays up through
        // the pirouettes.
        crate::nodes::troll_hair::append_troll_hair(
            target,
            &crate::nodes::TrollHairSpec {
                base: Vec2::new(center.x, center.y - radius.as_f64()),
                r: radius,
                anim: stashed.snapshot.anim,
                phase: RotationRad::new(0.6),
                up: Vec2::new(0.0, -1.0),
                wind: Vec2::ZERO,
                color: crate::palette::smearor(AccentColor::MexicanPink),
                alpha: Alpha::OPAQUE,
            },
        );
    }
}

/// The cute face - the air-hockey paddle's look ported to pacman:
/// a white eyeball with the pupil glancing along `heading` and a
/// blush cheek. `joy > 0` closes the eye to a happy wink arc and
/// pulls the blush rosy.
pub(crate) fn append_face(target: &mut CairoTarget, center: Vec2<Pixels>, radius: f64, heading: RotationRad, joy: Fraction, alpha: Alpha) {
    let polar = |distance: f64, angle: RotationRad| center + Vec2::<Pixels>::from_polar(distance, angle);
    let eye = polar(radius * 0.42, heading - RotationRad::new(0.85));
    if joy > Fraction::ZERO {
        // The satisfied wink: a smiling arc instead of the eye.
        target
            .stroke_arc(StrokeArc::new(
                Circle::new(eye, radius * 0.16),
                Arc::new(RotationRad::new(PI + 0.4), RotationRad::new(PI - 0.8)),
                Board::INK,
                Pixels::new((radius * 0.07) as f32),
                alpha,
            ))
            .ok();
    } else {
        target.fill_circle(FillCircle::new(Circle::new(eye, radius * 0.20), Board::INK, alpha)).ok();
        let pupil_pos = eye + Vec2::<Pixels>::from_polar(radius * 0.08, heading);
        target
            .fill_circle(FillCircle::new(Circle::new(pupil_pos, radius * 0.09), Board::BACKDROP, alpha))
            .ok();
    }
    let blush = polar(radius * 0.55, heading + RotationRad::new(0.9));
    target
        .fill_circle(FillCircle::new(Circle::new(blush, radius * (0.12 + 0.06 * joy.as_f64())), Board::DOOR, alpha * 0.5))
        .ok();
}
