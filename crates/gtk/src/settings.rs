//! The persisted settings - the card's picks survive restarts.

use crate::InputMode;
use crate::sound::SoundMode;
use parcman_model::GameConfig;
use parcman_model::Score;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_color::Alpha;
use smearor_commons_geometry::Fraction;
use smearor_commons_xdg::AppDirs;
use tracing::warn;

/// The settings file name inside the app's config dir.
const FILE: &str = "parcman.json";

/// What the menu card persists: the tuned game config, the
/// backdrop opacity and the all-time record.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The game rules - speeds, durations, radii.
    pub game: GameConfig,
    /// The backdrop/board opacity.
    pub background_opacity: Alpha,
    /// The best score ever reached - restored into each session.
    pub high_score: Score,
    /// Which input steers pacman - the card's pick survives
    /// restarts; a CLI flag overrides it per launch.
    pub input_mode: InputMode,
    /// The sound voice - samples, synthesizer or 8-bit.
    pub sound_mode: SoundMode,
    /// The sound tab's master switch.
    pub sound_enabled: bool,
    /// The effect cues' loudness.
    pub sfx_volume: Fraction,
    /// The background-music master switch.
    pub music_enabled: bool,
    /// The track's loudness.
    pub music_volume: Fraction,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            game: GameConfig::default(),
            background_opacity: Alpha::OPAQUE,
            high_score: Score::ZERO,
            input_mode: InputMode::Auto,
            sound_mode: SoundMode::default(),
            sound_enabled: true,
            sfx_volume: Fraction::new(0.8),
            music_enabled: true,
            music_volume: Fraction::new(0.5),
        }
    }
}

impl Settings {
    /// Loads the persisted settings - `Default` on any failure.
    pub fn load() -> Self {
        let Some(path) = AppDirs::new("parcman").config_file(FILE) else {
            return Self::default();
        };
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Writes the settings back - failures only log, a read-only
    /// config dir must not take the session down.
    pub fn save(&self) {
        let dirs = AppDirs::new("parcman");
        let Some(dir) = dirs.config_dir() else { return };
        if let Err(error) = std::fs::create_dir_all(&dir) {
            warn!(%error, "config dir unavailable - settings not persisted");
            return;
        }
        let Some(path) = dirs.config_file(FILE) else { return };
        match serde_json::to_string_pretty(self) {
            Ok(json) => {
                if let Err(error) = std::fs::write(&path, json) {
                    warn!(%error, "settings write failed");
                }
            }
            Err(error) => warn!(%error, "settings serialization failed"),
        }
    }
}
