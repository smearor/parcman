//! [`GhostPortals`] - whether the hunters may use the portal edges.

use serde::Deserialize;
use serde::Serialize;
use smearor_commons_i18n::HasL10nKey;

/// The portal policy for ghosts - pacman always teleports, his
/// escape lanes are never affected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GhostPortals {
    /// Ghosts never teleport - the portals are pacman's alone.
    Off,
    /// Every hunter may teleport like pacman.
    On,
    /// The hunters' teleport unlocks as the difficulty rises -
    /// levels 3 and up.
    Dynamic,
}

impl GhostPortals {
    /// Every variant in card-toggle order - the toggle groups
    /// index off it.
    pub const ALL: [Self; 3] = [Self::Off, Self::On, Self::Dynamic];

    /// The variant's position in [`Self::ALL`].
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|variant| *variant == self).unwrap_or_default()
    }

    /// The variant at `index` in [`Self::ALL`] - the default out
    /// of bounds.
    pub fn at(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or_default()
    }

    /// Whether ghosts may teleport on `level`.
    pub fn allowed_at(&self, level: u16) -> bool {
        match self {
            Self::Off => false,
            Self::On => true,
            Self::Dynamic => level >= 3,
        }
    }
}

impl Default for GhostPortals {
    /// The easy default: ghosts keep out of the portals.
    fn default() -> Self {
        Self::Off
    }
}

impl HasL10nKey for GhostPortals {
    /// The i18n key labeling this variant on the ghosts card.
    fn l10n_key(&self) -> &str {
        match self {
            Self::Off => "portal-off",
            Self::On => "portal-on",
            Self::Dynamic => "portal-dynamic",
        }
    }
}
