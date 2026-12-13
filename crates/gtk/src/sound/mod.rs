//! [`Sounds`] - the board's effect cues: the wacka-wacka dot eat,
//! the energizer's power-up, the ghost gulp, the death slide and
//! the jingles. Two voices compete per cue: a decoded sample
//! (embedded from `assets`, an `--assets` dir overrides it
//! file-wise) and a synthesized tone - the card's toggle picks
//! which one plays.
//!
//! Everything fails soft: no device - the game logs the miss once
//! at start and stays silent.

mod hum;
mod sound_controls;
mod sound_mode;
mod sounds;
mod tone;

pub use hum::Hum;
pub use sound_controls::SoundControls;
pub use sound_mode::SoundMode;
pub use sounds::Sounds;
pub use tone::Tone;
