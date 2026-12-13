//! [`MusicTrack`] - which background track the game phase calls
//! for.

use parcman_model::GamePhase;

/// Which background track the game phase calls for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicTrack {
    /// On the title screen - `welcome_to_the_party`.
    Title,
    /// While a run plays - `namkey`.
    Game,
    /// On the intermission demo and the game-over stage -
    /// `good_times_are_now`.
    Intermission,
}

impl MusicTrack {
    /// All tracks, indexed by [`Self::index`].
    pub(crate) const ALL: [Self; 3] = [Self::Title, Self::Game, Self::Intermission];

    /// The track a game phase calls for - the running phases share
    /// the game track, the quiet stages the intermission one.
    pub(crate) fn of_phase(phase: GamePhase) -> Self {
        match phase {
            GamePhase::Title => Self::Title,
            GamePhase::Ready | GamePhase::Playing | GamePhase::Dying | GamePhase::Cleared => Self::Game,
            GamePhase::Intermission | GamePhase::GameOver => Self::Intermission,
        }
    }

    /// The embedded module bytes for this track.
    pub(crate) fn bytes(self) -> &'static [u8] {
        match self {
            Self::Title => include_bytes!("../../assets/music/alex_menchi__welcome_to_the_party.mod"),
            Self::Game => include_bytes!("../../assets/music/tobikomi__namkey.mod"),
            Self::Intermission => include_bytes!("../../assets/music/nooly__good_times_are_now.mod"),
        }
    }

    /// Slot in the decoded-module table.
    pub(crate) fn index(self) -> usize {
        Self::ALL.iter().position(|track| *track == self).unwrap_or(0)
    }
}
