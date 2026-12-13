//! [`SoundControls`] - the shared cells the card's sound tab owns.

use crate::sound::SoundMode;
use smearor_commons_geometry::Fraction;
use std::cell::Cell;
use std::rc::Rc;

/// The shared cells the card's sound tab owns - `Sounds` reads
/// them live.
pub struct SoundControls {
    /// The card's voice pick - samples, synthesizer or 8-bit.
    pub mode: Rc<Cell<SoundMode>>,
    /// The effect master switch - off mutes every cue.
    pub enabled: Rc<Cell<bool>>,
    /// Effect loudness `0.0..=1.0` - multiplies every cue volume.
    pub sfx_volume: Rc<Cell<Fraction>>,
    /// The background-music master switch.
    pub music_enabled: Rc<Cell<bool>>,
    /// Music loudness `0.0..=1.0` - applied to the track player.
    pub music_volume: Rc<Cell<Fraction>>,
}
