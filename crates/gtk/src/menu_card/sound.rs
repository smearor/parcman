//! The sound tab: the master and music toggles, the voice pick
//! (samples, synthesizer, 8-bit) and the loudness sliders.

use crate::labels::Labels;
use crate::menu_card::CardShared;
use crate::sound::SoundMode;
use gtk4::Box;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::prelude::*;
use smearor_commons_geometry::Fraction;
use std::rc::Rc;

/// The sound tab's page.
pub(crate) fn sound_page(shared: &Rc<CardShared>) -> Widget {
    let page = Box::new(Orientation::Vertical, 8);
    page.set_margin_top(8);
    page.set_margin_bottom(8);

    let off_on = [Labels::PortalOff, Labels::PortalOn];

    // The master toggle - off mutes every cue while the keep-alive
    // stream stays open.
    page.append(&super::toggle_group(Labels::SoundEnabled, &off_on, usize::from(shared.sound.enabled.get()), {
        let shared = shared.clone();
        move |index| {
            shared.sound.enabled.set(index == 1);
            (shared.persist)();
        }
    }));

    let voice_options = SoundMode::ALL;
    page.append(&super::toggle_group(Labels::SoundMode, &voice_options, shared.sound.mode.get().index(), {
        let shared = shared.clone();
        move |index| {
            shared.sound.mode.set(SoundMode::at(index));
            (shared.persist)();
        }
    }));

    // The background music - off stops the running track, on
    // restarts the current phase's track.
    page.append(&super::toggle_group(Labels::MusicEnabled, &off_on, usize::from(shared.sound.music_enabled.get()), {
        let shared = shared.clone();
        move |index| {
            shared.sound.music_enabled.set(index == 1);
            if let Some(sounds) = shared.sounds.borrow().as_ref() {
                sounds.refresh_music();
            }
            (shared.persist)();
        }
    }));

    // Loudness sliders: one for the effect cues, one for the
    // background track - the music slider retunes the running
    // player live.
    page.append(&super::slider(Labels::SliderSfxVolume, 0.0..=1.0, shared.sound.sfx_volume.get().as_f64(), {
        let shared = shared.clone();
        move |value| {
            shared.sound.sfx_volume.set(Fraction::new(value));
            (shared.persist)();
        }
    }));
    page.append(&super::slider(Labels::SliderMusicVolume, 0.0..=1.0, shared.sound.music_volume.get().as_f64(), {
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
