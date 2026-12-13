//! [`Hum`] - the keep-alive tone that holds the mixer stream open.

use rodio::ChannelCount;
use rodio::SampleRate;
use rodio::Source;
use std::num::NonZero;
use std::time::Duration;

/// The synthesis rate - plenty for sub-kHz thocks and chirps.
pub(crate) const RATE: u32 = 44_100;

/// The keep-alive tone: an 18 Hz sine at 10% amplitude - below
/// the audible band (hearing starts ~20 Hz) and far below what a
/// tabletop speaker can reproduce, but a nonzero signal that keeps
/// the sink's stream and any downstream amp awake. Ultrasonic was
/// considered, but 25 kHz sits above the Nyquist limit of every
/// standard device rate (24 kHz at 48 kHz).
pub struct Hum(u32);

impl Hum {
    /// The keep-alive tone from tick zero.
    pub(crate) fn new() -> Self {
        Self(0)
    }
}

impl Iterator for Hum {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let phase = self.0 as f32 / RATE as f32;
        self.0 = self.0.wrapping_add(1);
        Some((phase * 18.0 * std::f32::consts::TAU).sin() * 0.1)
    }
}

impl Source for Hum {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        NonZero::<u16>::new(1).unwrap_or(NonZero::<u16>::MIN)
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::<u32>::new(RATE).unwrap_or(NonZero::<u32>::MIN)
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
