//! The sound tab: the master and music toggles, the voice pick
//! (samples, synthesizer, 8-bit) and the loudness sliders.

use crate::i18n::l10n;
use crate::menu_card::CardShared;
use crate::sound::SoundMode;
use gtk4::Align;
use gtk4::Box;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::Switch;
use gtk4::Widget;
use gtk4::prelude::*;
use smearor_commons_geometry::Fraction;
use std::rc::Rc;

/// The sound tab's page.
pub(crate) fn sound_page(shared: &Rc<CardShared>) -> Widget {
    let page = Box::new(Orientation::Vertical, 8);
    page.set_margin_top(8);
    page.set_margin_bottom(8);

    // The master toggle - off mutes every cue while the keep-alive
    // stream stays open.
    page.append(&switch_row(&l10n().message("sound-enabled"), shared.sound.enabled.get(), {
        let shared = shared.clone();
        move |state| {
            shared.sound.enabled.set(state);
            (shared.persist)();
        }
    }));

    let voice_options = [l10n().message("sound-samples"), l10n().message("sound-synth"), l10n().message("sound-chiptune")];
    page.append(&super::toggle_group(&l10n().message("sound-mode"), &voice_options, shared.sound.mode.get().index(), {
        let shared = shared.clone();
        move |index| {
            shared.sound.mode.set(SoundMode::at(index));
            (shared.persist)();
        }
    }));

    // The background music - off stops the running track, on
    // restarts the current phase's track.
    page.append(&switch_row(&l10n().message("music-enabled"), shared.sound.music_enabled.get(), {
        let shared = shared.clone();
        move |state| {
            shared.sound.music_enabled.set(state);
            if let Some(sounds) = shared.sounds.borrow().as_ref() {
                sounds.refresh_music();
            }
            (shared.persist)();
        }
    }));

    // Loudness sliders: one for the effect cues, one for the
    // background track - the music slider retunes the running
    // player live.
    page.append(&super::slider(&l10n().message("slider-sfx-volume"), 0.0..=1.0, shared.sound.sfx_volume.get().as_f64(), {
        let shared = shared.clone();
        move |value| {
            shared.sound.sfx_volume.set(Fraction::new(value));
            (shared.persist)();
        }
    }));
    page.append(&super::slider(&l10n().message("slider-music-volume"), 0.0..=1.0, shared.sound.music_volume.get().as_f64(), {
        let shared = shared.clone();
        move |value| {
            shared.sound.music_volume.set(Fraction::new(value));
            if let Some(sounds) = shared.sounds.borrow().as_ref() {
                sounds.refresh_music();
            }
            (shared.persist)();
        }
    }));
    page.upcast()
}

/// A labeled on/off switch row - the toggles' look mirrors the
/// slider rows above it.
fn switch_row(label: &str, initial: bool, on_toggle: impl Fn(bool) + 'static) -> Widget {
    let row = Box::new(Orientation::Horizontal, 6);
    let text = Label::new(Some(label));
    text.set_halign(Align::Start);
    text.set_hexpand(true);
    row.append(&text);
    let switch = Switch::new();
    switch.set_active(initial);
    switch.set_halign(Align::End);
    switch.connect_state_set(move |_, state| {
        on_toggle(state);
        glib::Propagation::Proceed
    });
    row.append(&switch);
    row.upcast()
}
