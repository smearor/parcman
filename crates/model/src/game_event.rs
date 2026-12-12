//! [`GameEvent`] - what the engine reports after a step.

use crate::GhostKind;
use crate::Level;
use crate::Lives;
use crate::Score;
use serde::Deserialize;
use serde::Serialize;

/// A single occurrence the engine produced while stepping.
///
/// Events are drained per `step` - consumers render flashes,
/// sounds and score updates from them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum GameEvent {
    /// A run started or resumed - actors reset on the board and the
    /// ready countdown runs.
    Readied,
    /// Pacman ate a dot - carries the resulting score.
    DotEaten {
        /// The score after the dot.
        score: Score,
    },
    /// Pacman ate an energizer - the ghosts turned frightened.
    /// Carries the resulting score.
    EnergizerEaten {
        /// The score after the energizer.
        score: Score,
    },
    /// Pacman ate a frightened ghost - carries the kind and the
    /// resulting score (the chain doubles per ghost).
    GhostEaten {
        /// The ghost that was eaten.
        ghost: GhostKind,
        /// The score after the ghost.
        score: Score,
    },
    /// A hunting ghost caught pacman - carries the lives left.
    PacmanCaught {
        /// The lives remaining after the catch.
        lives: Lives,
    },
    /// The run scored an extra life - carries the lives now held.
    ExtraLife {
        /// The lives after the award.
        lives: Lives,
    },
    /// The last dot was eaten - carries the freshly entered level.
    LevelCleared {
        /// The level the board switched to.
        level: Level,
    },
    /// The last life was spent - carries the final score.
    GameOver {
        /// The final score.
        score: Score,
    },
    /// A new run was started from the title or game-over screen -
    /// score reset, board at level 1.
    RunRestarted,
}
