//! [`Sounds`] - the board's effect cues and the running music
//! player on one shared mixer stream.

use crate::music::ModSource;
use crate::music::Modules;
use crate::music::MusicTrack;
use crate::sound::Hum;
use crate::sound::SoundControls;
use crate::sound::SoundMode;
use crate::sound::Tone;
use rodio::Decoder;
use rodio::DeviceSinkBuilder;
use rodio::MixerDeviceSink;
use rodio::Player;
use rodio::Source;
use rodio::source::Buffered;
use std::cell::Cell;
use std::cell::RefCell;
use std::fs::File;
use std::io::BufReader;
use std::io::Cursor;
use std::io::Read;
use std::io::Seek;
use std::path::Path;
use std::rc::Rc;
use tracing::warn;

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
/// The embedded CC0 samples - decoded once at start; dropping a
/// `.flac` of the same name into `assets/sounds` arms a cue.
const EMBEDDED: &[(&str, &[u8])] = &[];

/// A decoded cue, buffered for cheap replays - cloning reuses the
/// decoded samples.
type Cue = Buffered<Decoder<Box<dyn ReadSeek>>>;

/// Anything `Read + Seek` - the embedded `&'static [u8]` cursor
/// and the `--assets` file reader share the decoder type through
/// this trait object.
trait ReadSeek: Read + Seek + Send + Sync + 'static {}
impl<T: Read + Seek + Send + Sync + 'static> ReadSeek for T {}

/// The stream every cue plays through - `None` cues fall back to
/// their synthesized tone, a `None` sink stays silent.
pub struct Sounds {
    /// The shared mixer the cues and the track player feed.
    sink: MixerDeviceSink,
    /// The wakka-a sample - the open mouth half.
    wakka_a: Option<Cue>,
    /// The wakka-b sample - the closing mouth half.
    wakka_b: Option<Cue>,
    /// The energizer sample.
    energizer: Option<Cue>,
    /// The ghost-gulp sample.
    ghost: Option<Cue>,
    /// The death sample.
    death: Option<Cue>,
    /// The extra-life jingle sample.
    extra_life: Option<Cue>,
    /// The level-cleared jingle sample.
    cleared: Option<Cue>,
    /// The game-over jingle sample.
    game_over: Option<Cue>,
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
    /// The keep-alive player - an inaudible tone holds the mixer
    /// stream open, so idle-suspend never swallows a cue's first
    /// seconds. Held, not detached, so it outlives `Sounds`.
    _keep_alive: Player,
    /// The shared sound-tab cells.
    controls: Rc<SoundControls>,
}

impl Sounds {
    /// Opens the default audio sink and decodes the cues and the
    /// tracker modules - `--assets` files win over the embedded
    /// samples, embedded wins over the synthesizer. The title
    /// music starts right away. `None` when there is no output
    /// device; the game stays silent then.
    pub fn open(assets: Option<&Path>, controls: Rc<SoundControls>) -> Option<Self> {
        match DeviceSinkBuilder::open_default_sink() {
            Ok(sink) => {
                let keep_alive = Player::connect_new(sink.mixer());
                keep_alive.append(Hum::new());
                let sounds = Self {
                    sink,
                    wakka_a: load(assets, WAKKA_A_SAMPLE),
                    wakka_b: load(assets, WAKKA_B_SAMPLE),
                    energizer: load(assets, ENERGIZER_SAMPLE),
                    ghost: load(assets, GHOST_SAMPLE),
                    death: load(assets, DEATH_SAMPLE),
                    extra_life: load(assets, EXTRA_LIFE_SAMPLE),
                    cleared: load(assets, CLEARED_SAMPLE),
                    game_over: load(assets, GAME_OVER_SAMPLE),
                    modules: Modules::decode(),
                    music_player: RefCell::new(None),
                    music_track: Cell::new(None),
                    wakka_phase: Cell::new(false),
                    chain_step: Cell::new(0),
                    _keep_alive: keep_alive,
                    controls,
                };
                sounds.set_music(MusicTrack::Title);
                Some(sounds)
            }
            Err(error) => {
                warn!(%error, "no audio device - sound cues stay silent");
                None
            }
        }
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
        let (high, sample) = if phase { (520.0, &self.wakka_a) } else { (390.0, &self.wakka_b) };
        let synth = || Tone::new(high, 55, 30.0).sliding(3.0).amplify(0.5);
        let chip = || Tone::chip(high * 0.45, 45, 30.0, 4.0).amplify(0.5);
        self.voice(sample, synth, chip, 0.7);
    }

    /// An energizer: the power-up chord - and the ghost chain's
    /// pitch ladder resets to its first rung.
    pub fn energizer(&self) {
        self.chain_step.set(0);
        let synth = || Tone::new(392.0, 90, 50.0).mix(Tone::new(523.0, 140, 60.0).delayed(90)).amplify(0.55);
        let chip = || {
            Tone::chip(392.0, 60, 50.0, 0.0)
                .mix(Tone::chip(523.0, 60, 50.0, 0.0).delayed(60))
                .mix(Tone::chip(784.0, 120, 60.0, 0.0).delayed(120))
                .amplify(0.45)
        };
        self.voice(&self.energizer, synth, chip, 0.7);
    }

    /// A frightened ghost gulped: a bright two-note chime whose
    /// pitch climbs the chain's ladder - 200, 400, 800, 1600.
    pub fn ghost_eaten(&self) {
        let step = self.chain_step.get();
        self.chain_step.set((step + 1).min(4));
        let pitch = 660.0 * 1.25f32.powi(step as i32);
        let synth = move || Tone::new(pitch, 80, 45.0).mix(Tone::new(pitch * 1.5, 120, 55.0).delayed(80)).amplify(0.55);
        let chip = move || {
            Tone::chip(pitch, 50, 45.0, 0.0)
                .mix(Tone::chip(pitch * 1.5, 90, 55.0, 0.0).delayed(50))
                .amplify(0.45)
        };
        self.voice(&self.ghost, synth, chip, 0.75);
    }

    /// Pacman caught: the long slide down - the classic deflate.
    pub fn pacman_caught(&self) {
        self.chain_step.set(0);
        let synth = || Tone::new(620.0, 1100, 800.0).sliding(3.2).amplify(0.5);
        let chip = || Tone::chip(310.0, 1000, 750.0, 3.2).amplify(0.45);
        self.voice(&self.death, synth, chip, 0.8);
    }

    /// An extra life: the little fanfare.
    pub fn extra_life(&self) {
        let synth = || {
            Tone::new(523.0, 90, 60.0)
                .mix(Tone::new(659.0, 90, 60.0).delayed(90))
                .mix(Tone::new(784.0, 160, 70.0).delayed(180))
                .amplify(0.5)
        };
        let chip = || {
            Tone::chip(523.0, 60, 50.0, 0.0)
                .mix(Tone::chip(659.0, 60, 50.0, 0.0).delayed(60))
                .mix(Tone::chip(784.0, 60, 50.0, 0.0).delayed(120))
                .mix(Tone::chip(1047.0, 140, 60.0, 0.0).delayed(180))
                .amplify(0.4)
        };
        self.voice(&self.extra_life, synth, chip, 0.7);
    }

    /// The board cleared: a triumphant rising jingle.
    pub fn level_cleared(&self) {
        let synth = || {
            Tone::new(523.0, 90, 70.0)
                .mix(Tone::new(659.0, 90, 70.0).delayed(90))
                .mix(Tone::new(1047.0, 200, 90.0).delayed(180))
                .amplify(0.55)
        };
        let chip = || {
            Tone::chip(523.0, 70, 60.0, 0.0)
                .mix(Tone::chip(659.0, 70, 60.0, 0.0).delayed(70))
                .mix(Tone::chip(784.0, 70, 60.0, 0.0).delayed(140))
                .mix(Tone::chip(1568.0, 200, 80.0, 0.0).delayed(210))
                .amplify(0.45)
        };
        self.voice(&self.cleared, synth, chip, 0.75);
    }

    /// The run spent its last life: the low closing jingle.
    pub fn game_over(&self) {
        self.chain_step.set(0);
        let synth = || {
            Tone::new(392.0, 140, 90.0)
                .mix(Tone::new(311.0, 140, 90.0).delayed(140))
                .mix(Tone::new(262.0, 260, 110.0).delayed(280))
                .amplify(0.5)
        };
        let chip = || {
            Tone::chip(392.0, 100, 70.0, 0.0)
                .mix(Tone::chip(311.0, 100, 70.0, 0.0).delayed(100))
                .mix(Tone::chip(262.0, 220, 90.0, 0.0).delayed(200))
                .amplify(0.4)
        };
        self.voice(&self.game_over, synth, chip, 0.75);
    }

    /// Plays `cue` or one of the synthesized voices at `gain`
    /// times the effects slider - `mixer.add` queues the source
    /// onto the always-open stream, so dense dot runs never drop
    /// a wakka.
    fn voice<S, C>(&self, cue: &Option<Cue>, synth: impl Fn() -> S, chip: impl Fn() -> C, gain: f32)
    where
        S: Source + Send + 'static,
        C: Source + Send + 'static,
    {
        if !self.controls.enabled.get() {
            return;
        }
        let volume = gain * self.controls.sfx_volume.get().as_f64() as f32;
        match (self.controls.mode.get(), cue) {
            (SoundMode::Samples, Some(cue)) => self.sink.mixer().add(cue.clone().amplify(volume)),
            (SoundMode::Chiptune, _) => self.sink.mixer().add(chip()),
            _ => self.sink.mixer().add(synth()),
        }
    }
}

/// Decodes `assets/name` - the file wins over the embedded sample
/// of the same name; missing files yield `None` and the cue plays
/// its synthesized voice.
fn load(assets: Option<&Path>, name: &str) -> Option<Cue> {
    if let Some(path) = assets.map(|dir| dir.join(name))
        && path.exists()
    {
        match File::open(&path)
            .ok()
            .and_then(|file| Decoder::new(Box::new(BufReader::new(file)) as Box<dyn ReadSeek>).ok())
        {
            Some(decoder) => return Some(decoder.buffered()),
            None => warn!(path = %path.display(), "sound cue undecodable - embedded fallback"),
        }
    }
    EMBEDDED.iter().find(|(n, _)| *n == name).and_then(|(_, bytes)| {
        Decoder::new(Box::new(Cursor::new(bytes)) as Box<dyn ReadSeek>)
            .map(|decoder| decoder.buffered())
            .map_err(|error| warn!(%error, name, "embedded sound cue undecodable"))
            .ok()
    })
}
