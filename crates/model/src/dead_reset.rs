//! [`DeadReset`] - what a death resets on the board.

use serde::Deserialize;
use serde::Serialize;
use smearor_commons_i18n::HasL10nKey;

/// What pacman's death resets on the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeadReset {
    /// The classic arcade reset: the ghosts return to their house
    /// and pacman respawns on his fixed spawn.
    #[default]
    House,
    /// The lenient reset: the ghosts keep roaming the field and
    /// pacman respawns on the node farthest from every hunter.
    Field,
}

impl DeadReset {
    /// All variants in card-toggle order.
    pub const ALL: [Self; 2] = [Self::House, Self::Field];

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

impl HasL10nKey for DeadReset {
    /// The i18n key labeling this variant on the tuning card.
    fn l10n_key(&self) -> &str {
        match self {
            Self::House => "reset-house",
            Self::Field => "reset-field",
        }
    }
}
