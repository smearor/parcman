//! [`Sounds`] - the board's effect cues and the running music
//! player on one shared mixer stream.

use crate::music::Modules;
use crate::music::MusicTrack;
use crate::sound::SoundControls;
use crate::sound::SoundMode;
use rodio::Player;
use rodio::Source;
use smearor_commons_audio::AudioSink;
use smearor_commons_audio::Cue;
use smearor_commons_audio::ModSource;
use smearor_commons_audio::PitchFactor;
use smearor_commons_audio::Score;
use smearor_commons_noise::Splitmix64;
use std::cell::Cell;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

/// File name of the wakka-a cue - the open mouth half.
const WAKKA_A_SAMPLE: &str = "wakka-a.flac";
/// File name of the wakka-b cue - the closing mouth half.
const WAKKA_B_SAMPLE: &str = "wakka-b.flac";
/// File name of the energizer cue - the power-up.
const ENERGIZER_SAMPLE: &str = "energizer.flac";
/// File name of the ghost-gulp cue.
const GHOST_SAMPLE: &str = "ghost-eaten.flac";
/// File name of the death cue - the long slide down.
const DEATH_SAMPLE: &str = "death.flac";
/// File name of the extra-life jingle.
const EXTRA_LIFE_SAMPLE: &str = "extra-life.flac";
/// File name of the level-cleared jingle.
const CLEARED_SAMPLE: &str = "level-cleared.flac";
/// File name of the game-over jingle.
const GAME_OVER_SAMPLE: &str = "game-over.flac";
/// The embedded score specs - `assets/sounds/*.toml` overrides
/// them file-wise, like `*.flac` overrides the cue samples.
const EMBEDDED: &[(&str, &[u8])] = &[
    ("wakka-a-synth.toml", include_bytes!("../../assets/sounds/wakka-a-synth.toml")),
    ("wakka-a-chip.toml", include_bytes!("../../assets/sounds/wakka-a-chip.toml")),
    ("wakka-b-synth.toml", include_bytes!("../../assets/sounds/wakka-b-synth.toml")),
    ("wakka-b-chip.toml", include_bytes!("../../assets/sounds/wakka-b-chip.toml")),
    ("energizer-synth.toml", include_bytes!("../../assets/sounds/energizer-synth.toml")),
    ("energizer-chip.toml", include_bytes!("../../assets/sounds/energizer-chip.toml")),
    ("ghost-synth.toml", include_bytes!("../../assets/sounds/ghost-synth.toml")),
    ("ghost-chip.toml", include_bytes!("../../assets/sounds/ghost-chip.toml")),
    ("death-synth.toml", include_bytes!("../../assets/sounds/death-synth.toml")),
    ("death-chip.toml", include_bytes!("../../assets/sounds/death-chip.toml")),
    ("extra-life-synth.toml", include_bytes!("../../assets/sounds/extra-life-synth.toml")),
    ("extra-life-chip.toml", include_bytes!("../../assets/sounds/extra-life-chip.toml")),
    ("level-cleared-synth.toml", include_bytes!("../../assets/sounds/level-cleared-synth.toml")),
    ("level-cleared-chip.toml", include_bytes!("../../assets/sounds/level-cleared-chip.toml")),
    ("game-over-synth.toml", include_bytes!("../../assets/sounds/game-over-synth.toml")),
    ("game-over-chip.toml", include_bytes!("../../assets/sounds/game-over-chip.toml")),
];

/// One cue's voices - the decoded sample plus the synthesizer and
/// chiptune scores the mode toggle picks between.
struct Voices {
    /// The decoded sample - `None` keeps the synthesized voices.
    sample: Option<Cue>,
    /// The `*-synth.toml` score.
    synth: Option<Score>,
    /// The `*-chip.toml` score.
    chip: Option<Score>,
}

impl Voices {
    /// Loads all three voices of `stem` - the sample file and the
    /// two score specs, each assets-dir over embedded.
    fn load(assets: Option<&Path>, stem: &str, sample: &str, embedded: &[(&'static str, &'static [u8])]) -> Self {
        Self {
            sample: Cue::load(assets, sample, embedded),
            synth: Score::load(assets, &format!("{stem}-synth"), embedded),
            chip: Score::load(assets, &format!("{stem}-chip"), embedded),
        }
    }
}

/// The stream every cue plays through - `None` cues fall back to
/// their synthesized tone, a `None` sink stays silent.
pub struct Sounds {
    /// The shared mixer the cues and the track player feed.
    sink: AudioSink,
    /// The wakka-a voices - the open mouth half.
    wakka_a: Voices,
    /// The wakka-b voices - the closing mouth half.
    wakka_b: Voices,
    /// The energizer voices.
    energizer: Voices,
    /// The ghost-gulp voices.
    ghost: Voices,
    /// The death voices.
    death: Voices,
    /// The extra-life jingle voices.
    extra_life: Voices,
    /// The level-cleared jingle voices.
    cleared: Voices,
    /// The game-over jingle voices.
    game_over: Voices,
    /// The decoded tracker modules for the three music tracks.
    modules: Modules,
    /// The running track player - swapped on phase changes, held
    /// so a switch can stop it.
    music_player: RefCell<Option<Player>>,
    /// The track the current game phase calls for.
    music_track: Cell<Option<MusicTrack>>,
    /// Which wakka half plays next - the alternating chirp is the
    /// classic dot-eat rhythm.
    wakka_phase: Cell<bool>,
    /// The ghost-chain's pitch step - `EnergizerEaten` resets it,
    /// every gulp raises the chime.
    chain_step: Cell<u32>,
    /// The shared sound-tab cells.
    controls: Rc<SoundControls>,
    /// Per-play score `Param` sampler.
    rng: RefCell<Splitmix64>,
}

impl Sounds {
    /// Opens the default audio sink and decodes the cues, the
    /// score specs and the tracker modules - `--assets` files win
    /// over the embedded variants, embedded wins over silence. The
    /// title music starts right away. `None` when there is no
    /// output device; the game stays silent then.
    pub fn open(assets: Option<&Path>, controls: Rc<SoundControls>) -> Option<Self> {
        let sounds = Self {
            sink: AudioSink::open()?,
            wakka_a: Voices::load(assets, "wakka-a", WAKKA_A_SAMPLE, EMBEDDED),
            wakka_b: Voices::load(assets, "wakka-b", WAKKA_B_SAMPLE, EMBEDDED),
            energizer: Voices::load(assets, "energizer", ENERGIZER_SAMPLE, EMBEDDED),
            ghost: Voices::load(assets, "ghost", GHOST_SAMPLE, EMBEDDED),
            death: Voices::load(assets, "death", DEATH_SAMPLE, EMBEDDED),
            extra_life: Voices::load(assets, "extra-life", EXTRA_LIFE_SAMPLE, EMBEDDED),
            cleared: Voices::load(assets, "level-cleared", CLEARED_SAMPLE, EMBEDDED),
            game_over: Voices::load(assets, "game-over", GAME_OVER_SAMPLE, EMBEDDED),
            modules: Modules::decode(),
            music_player: RefCell::new(None),
            music_track: Cell::new(None),
            wakka_phase: Cell::new(false),
            chain_step: Cell::new(0),
            controls,
            rng: RefCell::new(Splitmix64::random()),
        };
        sounds.set_music(MusicTrack::Title);
        Some(sounds)
    }

    /// The game phase asks for `track` - a repeat request is a
    /// no-op, a change swaps the player on the mixer.
    pub fn set_music(&self, track: MusicTrack) {
        if self.music_track.get() == Some(track) {
            return;
        }
        self.music_track.set(Some(track));
        self.restart_music();
    }

    /// The music toggle or volume moved: the card calls this to
    /// start/stop the current track or retune it live.
    pub fn refresh_music(&self) {
        if let Some(player) = self.music_player.borrow().as_ref() {
            player.set_volume(self.controls.music_volume.get().as_f64() as f32);
        }
        if !self.controls.music_enabled.get() && self.music_player.borrow().is_some() {
            if let Some(player) = self.music_player.borrow_mut().take() {
                player.stop();
            }
        } else if self.controls.music_enabled.get() && self.music_player.borrow().is_none() {
            self.restart_music();
        }
    }

    /// Swaps the track player for the current phase's track -
    /// honors the music toggle.
    fn restart_music(&self) {
        if let Some(player) = self.music_player.borrow_mut().take() {
            player.stop();
        }
        if !self.controls.music_enabled.get() {
            return;
        }
        let Some(track) = self.music_track.get() else { return };
        let Some(module) = self.modules.get(track) else { return };
        let player = Player::connect_new(self.sink.mixer());
        player.set_volume(self.controls.music_volume.get().as_f64() as f32);
        player.append(ModSource::new(module));
        *self.music_player.borrow_mut() = Some(player);
    }

    /// A dot: the wacka-wacka - two alternating chirps, like the
    /// mouth opening and closing.
    pub fn dot(&self) {
        let phase = self.wakka_phase.replace(!self.wakka_phase.get());
        let voices = if phase { &self.wakka_a } else { &self.wakka_b };
        self.voice(voices, 0.7, PitchFactor::ONE);
    }

    /// An energizer: the power-up chord - and the ghost chain's
    /// pitch ladder resets to its first rung.
    pub fn energizer(&self) {
        self.chain_step.set(0);
        self.voice(&self.energizer, 0.7, PitchFactor::ONE);
    }

    /// A frightened ghost gulped: a bright two-note chime whose
    /// pitch climbs the chain's ladder - `1.25` per gulp.
    pub fn ghost_eaten(&self) {
        let step = self.chain_step.get();
        self.chain_step.set((step + 1).min(4));
        self.voice(&self.ghost, 0.75, PitchFactor::new(1.25f32.powi(step as i32)));
    }

    /// Pacman caught: the long slide down - the classic deflate.
    pub fn pacman_caught(&self) {
        self.chain_step.set(0);
        self.voice(&self.death, 0.8, PitchFactor::ONE);
    }

    /// An extra life: the little fanfare.
    pub fn extra_life(&self) {
        self.voice(&self.extra_life, 0.7, PitchFactor::ONE);
    }

    /// The board cleared: a triumphant rising jingle.
    pub fn level_cleared(&self) {
        self.voice(&self.cleared, 0.75, PitchFactor::ONE);
    }

    /// The run spent its last life: the low closing jingle.
    pub fn game_over(&self) {
        self.chain_step.set(0);
        self.voice(&self.game_over, 0.75, PitchFactor::ONE);
    }

    /// Plays `voices` - the sample at `gain` times the effects
    /// slider, the scores at their own mix levels (samples and
    /// scores carry their designed loudness separately).
    fn voice(&self, voices: &Voices, gain: f32, transpose: PitchFactor) {
        if !self.controls.enabled.get() {
            return;
        }
        match (self.controls.mode.get(), &voices.sample) {
            (SoundMode::Samples, Some(cue)) => self
                .sink
                .mixer()
                .add(cue.clone().amplify(gain * self.controls.sfx_volume.get().as_f64() as f32)),
            (SoundMode::Chiptune, _) => self.play_score(&voices.chip, transpose),
            _ => self.play_score(&voices.synth, transpose),
        }
    }

    /// Queues `score`'s freshly rendered chord at `transpose`
    /// pitch scale - `Param` ranges are sampled per play.
    fn play_score(&self, score: &Option<Score>, transpose: PitchFactor) {
        if let Some(score) = score {
            self.sink.mixer().add(score.chord_transposed(&mut self.rng.borrow_mut(), transpose));
        }
    }
}
