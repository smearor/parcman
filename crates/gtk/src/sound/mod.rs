//! [`Sounds`] - the board's effect cues: the wacka-wacka dot eat,
//! the energizer's power-up, the ghost gulp, the death slide and
//! the jingles. Three voices compete per cue: a decoded sample
//! (`assets/sounds/*.flac`), a synthesizer and a chiptune score
//! (`*.toml` specs, same override rule) - the card's toggle picks
//! which one plays.
//!
//! Everything fails soft: no device - the game logs the miss once
//! at start and stays silent.

mod sound_controls;
mod sound_mode;
mod sounds;

pub use sound_controls::SoundControls;
pub use sound_mode::SoundMode;
pub use sounds::Sounds;
