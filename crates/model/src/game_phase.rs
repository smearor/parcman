//! [`GamePhase`] - the top-level state machine of a run.

use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;

/// The phase the engine currently runs in.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GamePhase {
    /// The title screen before the first run: the maze idles and a
    /// touch or press starts the game.
    #[default]
    Title,
    /// The ready countdown before pacman and the ghosts are
    /// released - after a start, a death and a level clear.
    Ready,
    /// Live play - dots count, ghosts hunt, collisions kill.
    Playing,
    /// Pacman was caught - the death animation runs, then either
    /// `Ready` respawns or `GameOver` ends the run.
    Dying,
    /// The last dot is eaten - the cleared banner shows briefly
    /// before the next level's maze replaces the board.
    Cleared,
    /// No lives left - the score is final until a press starts a
    /// new run.
    GameOver,
    /// The attract-mode demo after idle title time: the remaining
    /// dots sweep away, then an autopilot pacman chases spawned
    /// pills while the ghosts dodge him - until a press starts a
    /// new run.
    Intermission,
}

impl Display for GamePhase {
    /// The phase name (`ready`, `playing`, `game over`, ...).
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Title => f.write_str("title"),
            Self::Ready => f.write_str("ready"),
            Self::Playing => f.write_str("playing"),
            Self::Dying => f.write_str("dying"),
            Self::Cleared => f.write_str("cleared"),
            Self::GameOver => f.write_str("game over"),
            Self::Intermission => f.write_str("intermission"),
        }
    }
}
