//! [`Tone`] - the synthesized cue voices: decaying bursts on a
//! sine or square oscillator with optional delay and pitch slide.

use crate::sound::hum::RATE;
use rodio::ChannelCount;
use rodio::SampleRate;
use rodio::Source;
use std::num::NonZero;
use std::time::Duration;

/// The oscillator shape of a [`Tone`].
#[derive(Debug, Clone, Copy)]
pub enum Wave {
    /// Smooth sine - the synthesizer voice.
    Sine,
    /// 50% duty square - the 8-bit voice.
    Square,
}

/// A decaying burst - milliseconds of a `freq` wave that fades
/// out exponentially, optionally delayed into the stream and
/// sliding its pitch down over the burst. The fallback voice for
/// cues whose sample is missing or whose toggle pick is the
/// synthesizer.
pub struct Tone {
    /// Ticks emitted so far.
    tick: u32,
    /// Silence before the burst, in ticks.
    delay: u32,
    /// Burst length in ticks.
    len: u32,
    /// Oscillator frequency.
    freq: f32,
    /// Exponential decay per tick - higher fades faster.
    decay: f32,
    /// The oscillator shape.
    wave: Wave,
    /// Pitch slide rate - the frequency decays `exp(-slide*t)`,
    /// `0.0` holds the pitch.
    slide: f32,
    /// Cycles accumulated - pitch slides bend the phase integral.
    cycles: f32,
}

impl Tone {
    /// A `freq` Hz sine burst of `ms` milliseconds decaying over
    /// `decay_ms`.
    pub fn new(freq: f32, ms: u32, decay_ms: f32) -> Self {
        Self {
            tick: 0,
            delay: 0,
            len: ms * RATE / 1000,
            freq,
            decay: 1000.0 / (decay_ms * RATE as f32).max(1.0),
            wave: Wave::Sine,
            slide: 0.0,
            cycles: 0.0,
        }
    }

    /// A `freq` Hz square-wave burst for the 8-bit voice -
    /// `slide` pulls the pitch down for the zap feel.
    pub fn chip(freq: f32, ms: u32, decay_ms: f32, slide: f32) -> Self {
        Self {
            wave: Wave::Square,
            slide,
            ..Self::new(freq, ms, decay_ms)
        }
    }

    /// The same tone sliding its pitch by `slide` - the wakka
    /// chirp and the death slide bend through this.
    pub fn sliding(mut self, slide: f32) -> Self {
        self.slide = slide;
        self
    }

    /// The same tone starting `ms` later - chime notes chain
    /// through this.
    pub fn delayed(mut self, ms: u32) -> Self {
        self.delay = ms * RATE / 1000;
        self
    }
}

impl Iterator for Tone {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let t = self.tick;
        self.tick += 1;
        if t < self.delay || t >= self.delay + self.len {
            return (t < self.delay + self.len).then_some(0.0);
        }
        let phase = (t - self.delay) as f32 / RATE as f32;
        let envelope = (-3.0 * (t - self.delay) as f32 * self.decay).exp();
        let instant_freq = self.freq * (-self.slide * phase).exp();
        self.cycles += instant_freq / RATE as f32;
        let sample = match self.wave {
            Wave::Sine => (self.cycles * std::f32::consts::TAU).sin(),
            Wave::Square => {
                if self.cycles.fract() < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
        };
        Some(sample * envelope)
    }
}

impl Source for Tone {
    fn current_span_len(&self) -> Option<usize> {
        Some((self.delay + self.len).saturating_sub(self.tick) as usize)
    }

    fn channels(&self) -> ChannelCount {
        NonZero::<u16>::new(1).unwrap_or(NonZero::<u16>::MIN)
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::<u32>::new(RATE).unwrap_or(NonZero::<u32>::MIN)
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32((self.delay + self.len) as f32 / RATE as f32))
    }
}
