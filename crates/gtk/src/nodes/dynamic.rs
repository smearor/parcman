//! The overlay entry point - maps the stash onto one cairo render
//! node painted through smearor-commons-drawing's [`CairoTarget`].

use crate::nodes::Stashed;
use crate::nodes::dots::append_demo_pill;
use crate::nodes::dots::append_dots;
use crate::nodes::dots::append_energizers;
use crate::nodes::ghost::append_ghost;
use crate::nodes::hud::append_banner;
use crate::nodes::hud::append_demo_score;
use crate::nodes::hud::append_hud;
use crate::nodes::pacman::append_pacman;
use crate::nodes::pads::append_pads;
use crate::nodes::powers::append_powers;
use gtk4::Snapshot;
use gtk4::graphene;
use gtk4::prelude::*;
use parcman_model::GamePhase;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_geometry::Size;

/// Appends the dynamic actors to `snapshot` - the [`CachedScene`]
/// overlay callback. The whole overlay records into one cairo node:
/// the board's pixel layout already resolves surface coordinates,
/// so the painters get plain numbers.
///
/// [`CachedScene`]: smearor_commons_drawing::CachedScene
pub fn append_dynamic(snapshot: &Snapshot, stashed: &Stashed) {
    let bounds = stashed.arena.bounds();
    let ctx = snapshot.append_cairo(&graphene::Rect::new(bounds.min.x as f32, bounds.min.y as f32, bounds.width() as f32, bounds.height() as f32));
    let mut target = CairoTarget::new(&ctx, Size::new(bounds.width() as u32, bounds.height() as u32));
    append_dots(&mut target, stashed);
    append_energizers(&mut target, stashed);
    append_demo_pill(&mut target, stashed);
    append_powers(&mut target, stashed);
    append_pads(&mut target, stashed);
    append_pacman(&mut target, stashed);
    for ghost in &stashed.snapshot.ghosts {
        append_ghost(&mut target, ghost, stashed.snapshot.anim, stashed.troll_hair, &stashed.arena, stashed.maze.as_ref());
    }
    // The intermission's pacman drags his demo score behind him.
    if stashed.snapshot.phase == GamePhase::Intermission {
        append_demo_score(&mut target, stashed);
    }
    // The annulus stage carries texts - the HUD only when nothing
    // else claims it (a run is live or dying), the banners else.
    if matches!(stashed.snapshot.phase, GamePhase::Playing | GamePhase::Dying) {
        append_hud(&mut target, stashed);
    } else {
        append_banner(&mut target, stashed);
    }
}
