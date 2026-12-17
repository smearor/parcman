//! The HUD and the phase banners. The table has no up, so no text
//! mirrors four times: instead the ghost house's annulus doubles as
//! a circular stage - texts run curved around its rim like coin
//! print, each side reads the stretch nearest to it upright, and the
//! band itself tints as the non-textual phase feedback.
//!
//! [`append_banner`]'s wordmark splits `PARCMAN` at its `ARC` -
//! the name is PACMAN + ARC, so the arc segment wears the brand's
//! celestial blue.

use crate::i18n::l10n;
use crate::labels::Labels;
use crate::nodes::Stashed;
use crate::nodes::paths::annulus_path;
use crate::nodes::paths::house_band;
use crate::nodes::paths::sector_path;
use crate::nodes::text::append_curved_text;
use crate::nodes::text::append_curved_text_in;
use crate::nodes::text::append_label;
use crate::nodes::text::select_font;
use crate::nodes::text::text_advance;
use crate::nodes::text_ring::TextRing;
use crate::palette::Board;
use cairo::FillRule;
use parcman_model::AccentColor;
use parcman_model::Arena;
use parcman_model::Fraction;
use parcman_model::GamePhase;
use parcman_model::GhostKind;
use parcman_model::GhostMode;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use smearor_commons_i18n::fl;
use std::f64::consts::FRAC_PI_2;
use std::f64::consts::PI;
use std::f64::consts::TAU;
use std::time::Duration;

/// The text ring radius - the annulus' middle circle.
fn text_radius(arena: &Arena) -> f64 {
    arena.house_radius().as_f64() - arena.corridor().as_f64() * 0.40
}

/// The in-game HUD - the same one-at-a-time carousel the banners
/// ride: score, record, level and the lives each take the ring in
/// turn, orbiting the house center so every table side gets its
/// upright stretch. The lives are not text but a fan of pacman
/// chips, mouths toward the board's midpoint.
pub(crate) fn append_hud(target: &mut CairoTarget, stashed: &Stashed) {
    let arena = &stashed.arena;
    let corridor = arena.corridor().as_f64();
    let center = arena.center();
    let anim = stashed.snapshot.anim.as_secs_f64();
    let radius = text_radius(arena);
    let at = anim * RING_SPIN;
    match (anim / ITEM_SECONDS) as usize % 4 {
        0 => {
            let text = fl!(l10n(), Labels::ScoreLabel, score = stashed.snapshot.score.value());
            append_curved_text(
                target,
                &text,
                TextRing { center, radius, at },
                Distance::new((corridor * 0.3).clamp(12.0, 48.0)),
                0.95,
                two_tone(&text, smearor_color(AccentColor::CelestialBlue), smearor_color(AccentColor::SelectiveYellow)),
            );
        }
        1 => {
            let text = fl!(l10n(), Labels::RecordLabel, score = stashed.snapshot.high.value());
            append_curved_text(
                target,
                &text,
                TextRing { center, radius, at },
                Distance::new((corridor * 0.28).clamp(12.0, 44.0)),
                0.8,
                two_tone(&text, smearor_color(AccentColor::SelectiveYellow), smearor_color(AccentColor::CelestialBlue)),
            );
        }
        2 => {
            let text = fl!(l10n(), Labels::LevelLabel, level = stashed.snapshot.level.0);
            append_curved_text(
                target,
                &text,
                TextRing { center, radius, at },
                Distance::new((corridor * 0.28).clamp(12.0, 44.0)),
                0.8,
                two_tone(&text, Board::INK, smearor_color(AccentColor::Malachite)),
            );
        }
        _ => {
            let life_r = corridor * 0.13;
            let lives = stashed.snapshot.lives.0;
            let step = (life_r * 2.4) / radius;
            let ctx = target.context();
            for i in 0..lives {
                let angle = at + (f64::from(i) - f64::from(lives.saturating_sub(1)) * 0.5) * step;
                let pos = center + Vec2::<Pixels>::from_polar(radius, RotationRad::new(angle));
                // The mouth faces the board's midpoint.
                let mouth = RotationRad::new(angle + PI);
                sector_path(
                    ctx,
                    pos,
                    Distance::new(life_r),
                    mouth + RotationRad::new(0.6),
                    mouth - RotationRad::new(0.6) + RotationRad::new(TAU),
                );
                smearor_color(AccentColor::SelectiveYellow).apply_rgba(ctx);
                ctx.fill().ok();
            }
        }
    }
}

/// Fills the house annulus with the phase's tint - the non-textual
/// feedback every side sees at once: ready pulses yellow, cleared
/// fades malachite, dying and game over fade mexican pink.
fn append_phase_tint(target: &mut CairoTarget, stashed: &Stashed) {
    let (color, alpha) = match stashed.snapshot.phase {
        GamePhase::Ready => (
            smearor_color(AccentColor::SelectiveYellow),
            0.10 + 0.10 * (stashed.snapshot.anim.as_secs_f64() * 6.0).sin().abs(),
        ),
        GamePhase::Cleared => (smearor_color(AccentColor::Malachite), stashed.snapshot.phase_progress.inverse().as_f64() * 0.25),
        GamePhase::GameOver | GamePhase::Dying => (smearor_color(AccentColor::MexicanPink), stashed.snapshot.phase_progress.inverse().as_f64() * 0.25),
        _ => return,
    };
    let (inner, outer) = house_band(&stashed.arena);
    let ctx = target.context();
    ctx.save().ok();
    ctx.set_fill_rule(FillRule::EvenOdd);
    annulus_path(ctx, stashed.arena.center(), inner, outer);
    color.apply_alpha(ctx, Alpha::new(alpha));
    ctx.fill().ok();
    ctx.restore().ok();
}

/// How fast the stage texts orbit the house center - one full turn
/// every ~12.5s, so every table side gets its upright stretch.
const RING_SPIN: f64 = 0.5;

/// Seconds each carousel message holds before the next takes the
/// ring.
const ITEM_SECONDS: f64 = 2.2;

/// One carousel message: the text, its size in corridor fractions
/// and its two-tone ink - the label reads in `color`, digits pick
/// up `accent`.
struct CarouselItem {
    /// The message text.
    text: String,
    /// The font size as a corridor fraction.
    size: f64,
    /// The label ink - the wordmark paints per letter instead.
    color: Color<f64>,
    /// The digit ink - scoreboard values stand out from the label.
    accent: Color<f64>,
}

impl CarouselItem {
    /// `color_at` for `append_curved_text` - digits in `accent`,
    /// the rest in `color`.
    fn color_at(&self) -> impl Fn(usize) -> Color<f64> {
        two_tone(&self.text, self.color, self.accent)
    }
}

/// `color_at` picking `accent` for digits, `color` elsewhere - the
/// scoreboard reads two-tone.
fn two_tone(text: &str, color: Color<f64>, accent: Color<f64>) -> impl Fn(usize) -> Color<f64> {
    let digit: Vec<bool> = text.chars().map(|ch| ch.is_ascii_digit()).collect();
    move |index| if digit.get(index).copied().unwrap_or_default() { accent } else { color }
}

/// The score/record pair the carousels rotate through after the
/// phase's own messages.
fn scoreboard(stashed: &Stashed) -> [CarouselItem; 2] {
    let score = fl!(l10n(), Labels::ScoreLabel, score = stashed.snapshot.score.value());
    let record = fl!(l10n(), Labels::RecordLabel, score = stashed.snapshot.high.value());
    [
        CarouselItem {
            text: score,
            size: 0.28,
            color: smearor_color(AccentColor::CelestialBlue),
            accent: smearor_color(AccentColor::SelectiveYellow),
        },
        CarouselItem {
            text: record,
            size: 0.28,
            color: smearor_color(AccentColor::SelectiveYellow),
            accent: smearor_color(AccentColor::CelestialBlue),
        },
    ]
}

/// The phase banners - one text at a time, curved on the house
/// ring and slowly orbiting the center: the long phases cycle a
/// little carousel (banner, hint, score, record).
pub(crate) fn append_banner(target: &mut CairoTarget, stashed: &Stashed) {
    append_phase_tint(target, stashed);
    let arena = &stashed.arena;
    let corridor = arena.corridor().as_f64();
    let center = arena.center();
    let anim = stashed.snapshot.anim.as_secs_f64();
    let radius = text_radius(arena);
    // The orbit angle every text shares - the ring never stops
    // turning, whatever takes the stage.
    let at = anim * RING_SPIN;
    match stashed.snapshot.phase {
        GamePhase::Ready => {
            let pulse = 0.85 + 0.15 * (anim * 6.0).sin().abs();
            append_curved_text(
                target,
                &fl!(l10n(), Labels::BannerReady),
                TextRing { center, radius, at },
                Distance::new((corridor * 0.34 * pulse).clamp(14.0, 60.0)),
                1.0,
                |_| smearor_color(AccentColor::SelectiveYellow),
            );
        }
        GamePhase::Cleared => {
            append_curved_text(
                target,
                &fl!(l10n(), Labels::BannerCleared),
                TextRing { center, radius, at },
                Distance::new((corridor * 0.36).clamp(16.0, 64.0)),
                1.0,
                |_| smearor_color(AccentColor::Malachite),
            );
            // The reward: pacman's joy dance on the stage's center.
            crate::nodes::pacman::append_joy(target, stashed);
        }
        GamePhase::GameOver => {
            let [score, record] = scoreboard(stashed);
            let items = [
                CarouselItem {
                    text: fl!(l10n(), Labels::BannerGameOver),
                    size: 0.34,
                    color: smearor_color(AccentColor::MexicanPink),
                    accent: smearor_color(AccentColor::MexicanPink),
                },
                CarouselItem {
                    text: fl!(l10n(), Labels::HintStart),
                    size: 0.2,
                    color: smearor_color(AccentColor::Malachite),
                    accent: smearor_color(AccentColor::Malachite),
                },
                score,
                record,
            ];
            let item = &items[(anim / ITEM_SECONDS) as usize % items.len()];
            append_curved_text(
                target,
                &item.text,
                TextRing { center, radius, at },
                Distance::new((corridor * item.size).clamp(13.0, 60.0)),
                1.0,
                item.color_at(),
            );
        }
        GamePhase::Title => append_title_screen(target, stashed),
        GamePhase::Intermission => {
            let [score, record] = scoreboard(stashed);
            let items = [
                CarouselItem {
                    text: fl!(l10n(), Labels::BannerTitle),
                    size: 0.28,
                    color: Board::INK,
                    accent: Board::INK,
                },
                CarouselItem {
                    text: fl!(l10n(), Labels::HintStart),
                    size: 0.2,
                    color: smearor_color(AccentColor::Malachite),
                    accent: smearor_color(AccentColor::Malachite),
                },
                score,
                record,
            ];
            let index = (anim / ITEM_SECONDS) as usize % items.len();
            if index == 0 {
                // The wordmark: p-ARC-man, ARC in brand blue on the
                // pacman-yellow hull.
                let arc_at = items[0].text.find("ARC").unwrap_or(usize::MAX);
                let hull = smearor_color(AccentColor::SelectiveYellow);
                let arc = smearor_color(AccentColor::CelestialBlue);
                append_curved_text(
                    target,
                    &items[0].text,
                    TextRing { center, radius, at },
                    Distance::new((corridor * 0.4).clamp(18.0, 72.0)),
                    1.0,
                    |i| {
                        if (arc_at..arc_at + 3).contains(&i) { arc } else { hull }
                    },
                );
            } else {
                let item = &items[index];
                append_curved_text(
                    target,
                    &item.text,
                    TextRing { center, radius, at },
                    Distance::new((corridor * item.size).clamp(12.0, 44.0)),
                    1.0,
                    item.color_at(),
                );
            }
        }
        _ => {}
    }
}

/// The title screen - a translucent board-sized disc dimming the
/// playfield beneath it, the wordmark orbiting its rim much larger
/// than the carousel ever gets, and a second ring inside the
/// wordmark cycling the start hint and the scoreboard in Bungee
/// Outline: the contour face reads like the maze's own floorplan.
fn append_title_screen(target: &mut CairoTarget, stashed: &Stashed) {
    let arena = &stashed.arena;
    let center = arena.center();
    let board = arena.radius().as_f64();
    let anim = stashed.snapshot.anim.as_secs_f64();
    let at = anim * RING_SPIN;
    let ctx = target.context();
    ctx.save().ok();
    ctx.arc(center.x, center.y, board * 0.985, 0.0, TAU);
    Board::BACKDROP.apply_alpha(ctx, Alpha::new(0.82));
    ctx.fill().ok();
    ctx.restore().ok();
    // The wordmark: p-ARC-man, ARC in brand blue on the hull.
    let title = fl!(l10n(), Labels::BannerTitle);
    let arc_at = title.find("ARC").unwrap_or(usize::MAX);
    let hull = smearor_color(AccentColor::SelectiveYellow);
    let arc = smearor_color(AccentColor::CelestialBlue);
    // The ARC breathes at the ready banner's rate, +/- 10%.
    let pulse = 1.0 + 0.10 * (anim * 6.0).sin();
    append_curved_text_in(
        target,
        &title,
        TextRing {
            center,
            radius: board * 0.8,
            at,
        },
        Distance::new(board * 0.21),
        1.0,
        "Sniglet",
        (
            |i| if (arc_at..arc_at + 3).contains(&i) { arc } else { hull },
            |i| if (arc_at..arc_at + 3).contains(&i) { pulse } else { 1.0 },
        ),
    );
    // The inner ring in the labyrinth face - the carousel items
    // keep their scoreboard inks but size as board fractions here,
    // not corridor ones.
    let [score, record] = scoreboard(stashed);
    let items = [
        CarouselItem {
            text: fl!(l10n(), Labels::HintStart),
            size: 0.09,
            color: smearor_color(AccentColor::Malachite),
            accent: smearor_color(AccentColor::Malachite),
        },
        CarouselItem { size: 0.075, ..score },
        CarouselItem { size: 0.075, ..record },
    ];
    let item = &items[(anim / ITEM_SECONDS) as usize % items.len()];
    // The ring breathes at the ready banner's rate, +/- 10%.
    let pulse = 1.0 + 0.10 * (anim * 6.0).sin();
    append_curved_text_in(
        target,
        &item.text.to_uppercase(),
        TextRing {
            center,
            radius: board * 0.55,
            at,
        },
        Distance::new(board * item.size * pulse),
        1.0,
        "Bungee Outline",
        (item.color_at(), |_| 1.0),
    );
    append_chase(target, stashed, board);
}

/// The third ring: pacman chases a ghost around the rim, between
/// the wordmark and the hint ring - his own orbit, running against
/// the texts' spin. The gap between them breathes: he closes in,
/// falls back, never quite catches him.
fn append_chase(target: &mut CairoTarget, stashed: &Stashed, board: f64) {
    let arena = &stashed.arena;
    let center = arena.center();
    let anim = stashed.snapshot.anim.as_secs_f64();
    let radius = board * 0.65;
    let fig = board * 0.032;
    // Counter-rotation: ahead is the decreasing angle.
    let travel = anim * -1.1;
    let gap = 0.32 + 0.18 * (anim * 0.8).sin();
    let heading = |theta: f64| RotationRad::new(theta - FRAC_PI_2);
    // The ghost - painted by the real ghost pipeline on a pose
    // fabricated for the spot on the ring.
    let ghost_theta = travel;
    let ghost = parcman_engine::GhostPose {
        kind: GhostKind::Pinky,
        position: center + Vec2::<Pixels>::from_polar(radius, RotationRad::new(ghost_theta)),
        heading: heading(ghost_theta),
        mode: GhostMode::Scatter,
        radius: Distance::new(fig),
        frightened_left: Duration::from_secs(60),
        in_house: false,
        alpha: Alpha::OPAQUE,
        wind: Vec2::ZERO,
        spin: Fraction::ZERO,
        held: false,
    };
    crate::nodes::ghost::append_ghost(target, &ghost, stashed.snapshot.anim, false, arena, stashed.maze.as_ref());
    // Pacman trails the gap behind - chomping as he runs.
    let pac_theta = ghost_theta + gap;
    let pac_pos = center + Vec2::<Pixels>::from_polar(radius, RotationRad::new(pac_theta));
    let pac_heading = heading(pac_theta);
    let openness = Fraction::new(0.55 + 0.4 * (anim * 9.0).sin().abs());
    let half_mouth = RotationRad::new(openness.as_f64() * parcman_engine::MOUTH_MAX);
    let ctx = target.context();
    sector_path(ctx, pac_pos, Distance::new(fig), pac_heading + half_mouth, pac_heading - half_mouth + RotationRad::new(TAU));
    smearor_color(AccentColor::SelectiveYellow).apply_rgba(ctx);
    ctx.fill().ok();
    crate::nodes::pacman::append_face(target, pac_pos, fig, pac_heading, Fraction::ZERO, Alpha::OPAQUE);
}

/// The intermission's trailing scoreboard - the demo pacman drags
/// "PUNKTE n" behind him, rotated to face outward like the ring
/// texts so the side he passes reads it upright.
pub(crate) fn append_demo_score(target: &mut CairoTarget, stashed: &Stashed) {
    let arena = &stashed.arena;
    let corridor = arena.corridor().as_f64();
    let center = arena.center();
    let pose = stashed.snapshot.pacman;
    let text = fl!(l10n(), Labels::ScoreLabel, score = stashed.snapshot.demo_score.value());
    let size = Distance::new((corridor * 0.22).clamp(11.0, 36.0));
    let ctx = target.context();
    select_font(ctx, size);
    // Behind his back: radius + half the label + a little gap.
    let heading = pose.heading.as_f64();
    let forward = Vec2::<Pixels>::new(heading.cos(), heading.sin());
    let mut pos = pose.position - forward * (pose.radius.as_f64() + text_advance(ctx, &text) / 2.0 + corridor * 0.12);
    // Never let the tag drift off the board's rim.
    let from_center = pos - center;
    let max_radius = arena.radius().as_f64() - corridor * 0.15;
    if from_center.magnitude_f64() > max_radius {
        pos = center + from_center.normalized() * max_radius;
    }
    // Rotate like a ring letter: the text's top faces away from
    // the center, readable from the side pacman is nearest to.
    let face = RotationRad::new(from_center.direction().as_f64() + FRAC_PI_2);
    append_label(target, &text, pos, face, size, 1.0, Board::INK);
}

/// `crate::palette::smearor` - shortened for the call sites above.
fn smearor_color(accent: AccentColor) -> Color<f64> {
    crate::palette::smearor(accent)
}
