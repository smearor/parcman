//! The touch powers' visuals - the drawn route's trail, the
//! decoy's scent pulse, the two-finger portal's open ends and the
//! slow motion's rim glow. Each reads straight off the snapshot,
//! so a disabled power simply never appears.

use crate::nodes::Stashed;
use crate::palette::Board;
use parcman_model::AccentColor;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::DrawPrimitiveOps;
use smearor_commons_drawing::FillCircle;
use smearor_commons_drawing::StrokeCircle;
use smearor_commons_drawing::StrokePolyline;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polyline;

/// The touch powers' overlay: route trail under the actors,
/// decoy and portal markers on top, the slow-motion rim last.
pub(crate) fn append_powers(target: &mut CairoTarget, stashed: &Stashed) {
    let snapshot = &stashed.snapshot;
    let corridor = stashed.arena.corridor().as_f64();
    let anim = snapshot.anim.as_secs_f64();

    // The drawn route: the line pacman will still run, trailing
    // from his nose through the queued waypoints.
    if !snapshot.route.is_empty() {
        let mut points = Vec::with_capacity(snapshot.route.len() + 1);
        points.push(snapshot.pacman.position);
        points.extend(snapshot.route.iter().copied());
        target
            .stroke_polyline(StrokePolyline::new(
                Polyline::from(points),
                crate::palette::smearor(AccentColor::SelectiveYellow),
                Pixels::new((corridor * 0.08) as f32),
                0.35,
            ))
            .ok();
    }

    // The decoy: a warm pulsing morsel with a scent ring breathing
    // out - the hunters smell it.
    if let Some(lure) = snapshot.lure {
        let pulse = 0.7 + 0.3 * (anim * 8.0).sin().abs();
        let r = corridor * 0.22;
        target.fill_circle(FillCircle::new(Circle::new(lure, r), Board::ENERGIZER, 0.8 * pulse)).ok();
        let wave = (anim * 1.6).fract();
        target
            .stroke_circle(StrokeCircle::new(
                Circle::new(lure, r * (1.0 + 2.2 * wave)),
                Board::ENERGIZER,
                Pixels::new((corridor * 0.06) as f32),
                (1.0 - wave) * 0.5,
            ))
            .ok();
    }

    // The touch portal: two breathing rings on the ends, joined
    // by a faint chord - step on either, out the other.
    if let Some(portal) = snapshot.portal {
        let pulse = 0.75 + 0.25 * (anim * 7.0).sin().abs();
        let r = corridor * 0.34;
        target
            .stroke_polyline(StrokePolyline::new(
                Polyline::from(vec![portal.a, portal.b]),
                crate::palette::smearor(AccentColor::CelestialBlue),
                Pixels::new((corridor * 0.05) as f32),
                0.3,
            ))
            .ok();
        for end in [portal.a, portal.b] {
            target
                .stroke_circle(StrokeCircle::new(
                    Circle::new(end, r * pulse),
                    crate::palette::smearor(AccentColor::CelestialBlue),
                    Pixels::new((corridor * 0.09) as f32),
                    0.85,
                ))
                .ok();
        }
    }

    // The slow motion's chill: a cool rim breathes around the
    // board while time runs thin.
    if snapshot.slowmo {
        target
            .stroke_circle(StrokeCircle::new(
                Circle::new(stashed.arena.center(), stashed.arena.radius().as_f64() * 0.97),
                crate::palette::smearor(AccentColor::CelestialBlue),
                Pixels::new((corridor * 0.14) as f32),
                0.25 + 0.2 * (anim * 4.0).sin().abs(),
            ))
            .ok();
    }
}
