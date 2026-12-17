//! [`MusicTrack`] - the board's background music: three Amiga
//! tracker modules rendered live by `xmrsplayer` (pure Rust, no
//! codec libraries). [`ModSource`] adapts a decoded
//! [`xmrs::Module`] into a [`rodio::Source`], so a track joins
//! the same mixer stream as the effect cues and the keep-alive
//! tone.

mod modules;
mod music_track;

pub use modules::Modules;
pub use music_track::MusicTrack;
