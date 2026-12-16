//! [`SoundMode`] - which voice a cue plays.

use serde::Deserialize;
use serde::Serialize;
use smearor_commons_i18n::HasL10nKey;

/// Which voice a cue plays - the card's toggle writes this shared
/// pick, the cue methods read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SoundMode {
    /// The decoded samples - embedded or from `--assets`.
    #[default]
    Samples,
    /// The synthesized tones.
    Synthesizer,
    /// The 8-bit voice - square-wave blips and arpeggios.
    Chiptune,
}

impl SoundMode {
    /// Every variant in card-toggle order - the toggle group
    /// indexes off it.
    pub const ALL: [Self; 3] = [Self::Samples, Self::Synthesizer, Self::Chiptune];

    /// The variant's position in [`Self::ALL`].
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|variant| *variant == self).unwrap_or_default()
    }

    /// The variant at `index` in [`Self::ALL`] - the default out
    /// of bounds.
    pub fn at(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or_default()
    }
}

impl HasL10nKey for SoundMode {
    /// The i18n key labeling this variant in the sound mode group.
    fn l10n_key(&self) -> &str {
        match self {
            Self::Samples => "sound-samples",
            Self::Synthesizer => "sound-synth",
            Self::Chiptune => "sound-chiptune",
        }
    }
}
