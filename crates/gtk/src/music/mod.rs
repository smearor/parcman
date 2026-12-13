//! [`MusicTrack`] - the board's background music: three Amiga
//! tracker modules rendered live by `xmrsplayer` (pure Rust, no
//! codec libraries). [`ModSource`] adapts a decoded
//! [`xmrs::Module`] into a [`rodio::Source`], so a track joins
//! the same mixer stream as the effect cues and the keep-alive
//! tone.

mod mod_source;
mod modules;
mod music_track;

pub use mod_source::ModSource;
pub use modules::Modules;
pub use music_track::MusicTrack;
