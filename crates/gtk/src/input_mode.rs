//! [`InputMode`] - which input steers pacman.

use serde::Deserialize;
use serde::Serialize;
use smearor_commons_i18n::HasL10nKey;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

/// The pacman input sources the game accepts.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InputMode {
    /// Touch on the board plus tangibles when the daemon is
    /// reachable.
    #[default]
    Auto,
    /// Multi-touch on the board only.
    Touch,
    /// Tangible objects from the daemon only.
    Tangibles,
}

impl InputMode {
    /// Every variant in card-toggle order - the toggle group
    /// indexes off it.
    pub const ALL: [Self; 3] = [Self::Auto, Self::Touch, Self::Tangibles];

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

/// Unknown [`InputMode`] in a CLI argument.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown input mode: {0} - expected auto, touch or tangibles")]
pub struct ParseInputModeError(String);

impl FromStr for InputMode {
    type Err = ParseInputModeError;

    /// Parses `auto`, `touch` or `tangibles`, case-insensitive.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "touch" => Ok(Self::Touch),
            "tangibles" => Ok(Self::Tangibles),
            _ => Err(ParseInputModeError(value.to_string())),
        }
    }
}

impl Display for InputMode {
    /// The mode name.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Auto => f.write_str("auto"),
            Self::Touch => f.write_str("touch"),
            Self::Tangibles => f.write_str("tangibles"),
        }
    }
}

impl HasL10nKey for InputMode {
    /// The i18n key labeling this variant in the input toggle group.
    fn l10n_key(&self) -> &str {
        match self {
            Self::Auto => "input-auto",
            Self::Touch => "input-touch",
            Self::Tangibles => "input-tangibles",
        }
    }
}
