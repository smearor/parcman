//! [`ModSource`] - a decoded tracker module rendered as an infinite
//! [`rodio::Source`].

use rodio::ChannelCount;
use rodio::SampleRate;
use rodio::Source;
use std::num::NonZero;
use std::time::Duration;
use xmrs::core::module::Module;
use xmrsplayer::xmrsplayer::XmrsPlayer;

/// The render rate the tracker player works at - matches the
/// effect cue rate.
const RATE: u32 = 44_100;

/// A decoded [`Module`] rendered as an infinite [`Source`] - when
/// the player runs out (a module without a loop point), it
/// restarts at the top.
pub struct ModSource {
    /// The decoded tracker data the player reads.
    module: &'static Module,
    /// The running tracker player - interleaved stereo `i16`s.
    player: XmrsPlayer<'static>,
}

impl ModSource {
    /// Starts a fresh playback of `module` - song 0, looping
    /// (the sequencer's default `max_loop_count` is unbounded).
    pub fn new(module: &'static Module) -> Self {
        Self {
            module,
            player: XmrsPlayer::new(module, RATE, 0),
        }
    }
}

impl Iterator for ModSource {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(sample) = self.player.next() {
            return Some(sample as f32 / 32768.0);
        }
        self.player = XmrsPlayer::new(self.module, RATE, 0);
        self.player.next().map(|sample| sample as f32 / 32768.0)
    }
}

impl Source for ModSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        NonZero::<u16>::new(2).unwrap_or(NonZero::<u16>::MIN)
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::<u32>::new(RATE).unwrap_or(NonZero::<u32>::MIN)
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
