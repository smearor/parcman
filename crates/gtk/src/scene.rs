//! [`Scene`] - window, floating board, cached scene, engine and the
//! input wiring - the game's wiring pattern, like `air-hockey`'s.

use crate::GuiOptions;
use crate::InputMode;
use crate::i18n::l10n;
use crate::labels::Labels;
use crate::menu_card;
use crate::menu_card::CardShared;
use crate::menu_card::MenuHandles;
use crate::metrics::PipelineStats;
use crate::music::MusicTrack;
use crate::nodes::Stashed;
use crate::raster;
use crate::settings::Settings;
use crate::sound::SoundControls;
use crate::sound::Sounds;
use crate::static_key::StaticKey;
use crate::tangible_input::TangibleTracker;
use crate::touch_input::TouchTracker;
use floating_board::FloatingBoard;
use glib::Propagation;
use gtk4::Application;
use gtk4::ApplicationWindow;
use gtk4::CssProvider;
use gtk4::EventControllerLegacy;
use gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION;
use gtk4::gdk;
use gtk4::gdk::Display;
use gtk4::gdk::Toplevel;
use gtk4::gdk::ToplevelState;
use gtk4::glib::ControlFlow;
use gtk4::gsk;
use gtk4::prelude::*;
use gtk4::style_context_add_provider_for_display;
use parcman_engine::ParcmanEngine;
use parcman_model::GameConfig;
use parcman_model::GameEvent;
use parcman_model::GamePhase;
use parcman_model::Maze;
use parcman_model::TrollHair;
use parcman_tangibles::Endpoint;
use smearor_commons_buffer::SpareEntry;
use smearor_commons_buffer::SparePool;
use smearor_commons_buffer::Stride;
use smearor_commons_color::Alpha;
use smearor_commons_drawing::CachedScene;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;
use smearor_commons_i18n::LabelI18nExt;
use smearor_commons_layer::LayerConfig;
use smearor_commons_layer::apply_layer_shell;
use smearor_commons_timing::FrameLimiter;
use smearor_commons_timing::FrameRate;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::SyncSender;
use std::time::Duration;
use std::time::Instant;
use tracing::debug;
use tracing::error;

/// Largest step the engine is asked to make - a stalled frame
/// (debugger, suspend/resume) must not tunnel the actors.
const MAX_FRAME_DT: Duration = Duration::from_millis(50);

/// The parcman scene: the window with the floating board over the
/// cached scene, the shared engine and the input trackers - kept as
/// `Rc`s the closures reach into.
pub struct Scene {
    /// The application window - it keeps the floating board (its
    /// child widget) alive for the session.
    pub window: ApplicationWindow,
    /// The static-layer + overlay widget painting the board - the
    /// board's content.
    scene_widget: CachedScene,
    /// The headless game simulation.
    pub engine: Rc<RefCell<ParcmanEngine>>,
    /// The raster thread's job queue - one repaint in flight.
    render_tx: SyncSender<raster::StaticJob>,
    /// The rolling pipeline measurements - stages report on the
    /// `parcman::pipeline` tracing target.
    metrics: RefCell<PipelineStats>,
    /// Forces a repaint while the world is quiet - opacity and
    /// slider changes, run restarts.
    needs_frame: Rc<Cell<bool>>,
    /// Backdrop and board alpha - `1.0` is opaque.
    background_opacity: Rc<Cell<Alpha>>,
    /// The touch/mouse tracker.
    touches: Rc<RefCell<TouchTracker>>,
    /// The tangible tracker.
    tangibles: Rc<RefCell<TangibleTracker>>,
    /// The menu card's live labels.
    handles: Rc<MenuHandles>,
    /// Persists the whole setting set - card picks and the record.
    persist: Rc<dyn Fn()>,
    /// The input source the card's pick requests - the tick
    /// re-wires the controllers when it diverges from
    /// `input_applied`.
    input_mode: Rc<Cell<InputMode>>,
    /// The mode the wiring currently serves.
    input_applied: Cell<InputMode>,
    /// The tangible bridge's consumer - aborting it drops the
    /// receiver, which ends the daemon thread.
    tangibles_handle: RefCell<Option<glib::JoinHandle<()>>>,
    /// The daemon endpoint the tangible bridge connects to.
    endpoint: Option<String>,
    /// The instant the sim was last drained - sim time advances by
    /// real elapsed time exactly once per tick.
    last_step: Rc<Cell<Instant>>,
    /// The engine generation the last submitted frame carried - the
    /// tick only re-renders when the sim moved on.
    last_generation: Cell<u64>,
    /// The static layer key the worker last got - a new key submits
    /// a repaint job.
    last_static_key: RefCell<Option<StaticKey>>,
    /// The maze the stash carries - refreshed when the spec changes
    /// (level switch).
    maze: RefCell<Arc<Maze>>,
    /// The frozen snapshot+layout the overlay paints from - written
    /// every submitted tick.
    stash: Rc<RefCell<Option<Stashed>>>,
    /// The surface size the engine's board was last laid out on.
    surface_size: Cell<Vec2<Pixels>>,
    /// Whether the surface is minimized/hidden - the tick skips its
    /// work then.
    occluded: Rc<Cell<bool>>,
    /// Caps the repaint cadence below the display's vsync.
    tick_limiter: Rc<FrameLimiter>,
    /// The previous tick-callback invocation - the frame-limit
    /// rounding compares the wait against half its dt.
    previous_tick: Cell<Option<Instant>>,
    /// When the limiter last let a tick through.
    last_executed_tick: Cell<Option<Instant>>,
    /// The phase the previous tick saw - a transition into `Playing`
    /// folds an open menu card.
    last_phase: Rc<Cell<GamePhase>>,
    /// The effect cues and the running track - `None` on hosts
    /// without an audio device.
    sounds: Rc<RefCell<Option<Sounds>>>,
}

impl Scene {
    /// Builds the whole scene on `application` - window, board,
    /// engine, inputs - and presents it.
    pub fn build(application: &Application, options: &GuiOptions) {
        let settings = Settings::load();
        let window = ApplicationWindow::new(application);
        window.set_title(Some("parcman"));
        let layer_shell = LayerConfig {
            layer: options.layer,
            namespace: Some("parcman".to_string()),
            ..Default::default()
        };
        let is_layer = apply_layer_shell(&window, &layer_shell);
        if !is_layer {
            if options.layer.is_some() {
                tracing::warn!("layer-shell unsupported on this display - running as a regular window");
            }
            window.set_default_size(options.window_size.x, options.window_size.y);
        }

        // The font palette - Sniglet for board text, Metropolis
        // for card widgets.
        crate::FONTS.install_app("parcman");

        // The window needs a transparent background while the
        // backdrop alpha is below 1 - an opaque theme background
        // would sit under the dimmed board and hide the desktop.
        let provider = CssProvider::new();
        provider.load_from_string(include_str!("style.css"));
        if let Some(display) = Display::default() {
            style_context_add_provider_for_display(&display, &provider, STYLE_PROVIDER_PRIORITY_APPLICATION);
        }

        // The board: a single CachedScene - the static maze layer
        // underneath, the dynamic actors as GSK nodes in the
        // overlay.
        let scene_widget = CachedScene::new();
        scene_widget.set_hexpand(true);
        scene_widget.set_vexpand(true);
        let spare_pool = SparePool::default();
        scene_widget.set_spare_pool(Some(spare_pool.clone()));
        let stash = Rc::new(RefCell::new(None::<Stashed>));
        scene_widget.set_overlay({
            let stash = stash.clone();
            move |gsk_snapshot, _transform| {
                if let Some(stashed) = stash.borrow().as_ref() {
                    crate::nodes::append_dynamic(gsk_snapshot, stashed);
                }
            }
        });
        let board = FloatingBoard::new(&scene_widget);
        board.set_vexpand(true);
        window.set_child(Some(&board));

        // The engine's first layout guesses the window size - the
        // tick re-lays it on the widget's real allocation.
        let mut config: GameConfig = settings.game.clone();
        if let Some(factor) = options.pacman_speed_factor {
            config.pacman_speed_factor = factor;
        }
        if let Some(factor) = options.ghost_speed_factor {
            config.ghost_speed_factor = factor;
        }
        let guess = Vec2::<Pixels>::new(options.window_size.x as f64, options.window_size.y as f64);
        let engine = match ParcmanEngine::new(config, guess) {
            Ok(engine) => Rc::new(RefCell::new(engine)),
            Err(error) => {
                error!(%error, "engine failed to build");
                return;
            }
        };
        // The persisted record is the bar the session keeps beating.
        engine.borrow_mut().seed_high(settings.high_score);
        // The CLI flag wins per launch, else the persisted pick.
        let input_mode = Rc::new(Cell::new(options.input.unwrap_or(settings.input_mode)));
        let maze = RefCell::new(Arc::new(engine.borrow().maze().clone()));
        let (render_tx, frame_rx) = raster::spawn();
        let needs_frame = Rc::new(Cell::new(true));
        let background_opacity = Rc::new(Cell::new(if options.background_opacity != Alpha::OPAQUE {
            options.background_opacity
        } else {
            settings.background_opacity
        }));
        // The sound tab's shared cells seed from the persisted
        // settings - the card writes them, `Sounds` reads them live.
        let sound_controls = Rc::new(SoundControls {
            mode: Rc::new(Cell::new(settings.sound_mode)),
            enabled: Rc::new(Cell::new(settings.sound_enabled)),
            sfx_volume: Rc::new(Cell::new(settings.sfx_volume)),
            music_enabled: Rc::new(Cell::new(settings.music_enabled)),
            music_volume: Rc::new(Cell::new(settings.music_volume)),
        });
        // No audio device keeps the game silent - `None`, not fatal.
        let sounds = Rc::new(RefCell::new(Sounds::open(options.assets.as_deref(), sound_controls.clone())));
        // Every card change persists the whole setting set.
        let persist: Rc<dyn Fn()> = {
            let engine = engine.clone();
            let background_opacity = background_opacity.clone();
            let input_mode = input_mode.clone();
            let sound_controls = sound_controls.clone();
            Rc::new(move || {
                Settings {
                    game: engine.borrow().config().clone(),
                    background_opacity: background_opacity.get(),
                    high_score: engine.borrow().high(),
                    input_mode: input_mode.get(),
                    sound_mode: sound_controls.mode.get(),
                    sound_enabled: sound_controls.enabled.get(),
                    sfx_volume: sound_controls.sfx_volume.get(),
                    music_enabled: sound_controls.music_enabled.get(),
                    music_volume: sound_controls.music_volume.get(),
                }
                .save();
            })
        };
        let card_shared = Rc::new(CardShared {
            background_opacity: background_opacity.clone(),
            needs_frame: needs_frame.clone(),
            persist: persist.clone(),
            input_mode: input_mode.clone(),
            sound: sound_controls,
            sounds: sounds.clone(),
        });
        let handles = Rc::new(menu_card::build(&board, engine.clone(), card_shared));
        // The menu card's close chrome removes the card like any
        // other - closing it ends the game.
        board.connect_card_removed({
            let window = window.clone();
            move |_, card| {
                if card.id().as_str() == "menu" {
                    window.close();
                }
            }
        });
        let scene = Rc::new(Self {
            window,
            scene_widget,
            engine,
            render_tx,
            metrics: RefCell::new(PipelineStats::new()),
            needs_frame,
            background_opacity,
            touches: Rc::new(RefCell::new(TouchTracker::default())),
            tangibles: Rc::new(RefCell::new(TangibleTracker::default())),
            handles,
            persist: persist.clone(),
            input_mode: input_mode.clone(),
            input_applied: Cell::new(input_mode.get()),
            tangibles_handle: RefCell::new(None),
            endpoint: options.endpoint.clone(),
            last_step: Rc::new(Cell::new(Instant::now())),
            last_generation: Cell::new(0),
            last_static_key: RefCell::new(None),
            maze,
            stash,
            surface_size: Cell::new(Vec2::ZERO),
            occluded: Rc::new(Cell::new(false)),
            tick_limiter: Rc::new(FrameLimiter::new(FrameRate::new(60.0))),
            previous_tick: Cell::new(None),
            last_executed_tick: Cell::new(None),
            last_phase: Rc::new(Cell::new(GamePhase::Title)),
            sounds,
        });
        scene.install_tick();
        scene.install_touch();
        scene.install_keys();
        scene.apply_input_mode(scene.input_mode.get());
        // A quit mid-run would otherwise lose the record.
        scene.window.connect_close_request({
            let scene = scene.clone();
            move |_| {
                (scene.persist)();
                Propagation::Proceed
            }
        });
        scene.window.present();
        scene.install_occlusion();
        scene.install_frame_sink(frame_rx);
    }

    /// The frame sink: a `spawn_local` consumer takes finished
    /// static rasters off the channel the moment the worker pushes
    /// them and uploads them onto the scene.
    fn install_frame_sink(self: &Rc<Self>, frame_rx: async_channel::Receiver<raster::StaticFrame>) {
        let scene = self.clone();
        glib::MainContext::default().spawn_local(async move {
            while let Ok(frame) = frame_rx.recv().await {
                scene
                    .metrics
                    .borrow_mut()
                    .record_frame(frame.queue, frame.raster, frame.submitted_at, frame.finished_at);
                let surface = frame.data.into_inner();
                let (width, height, stride) = (surface.width(), surface.height(), surface.stride());
                if let Ok(data) = surface.take_data() {
                    let entry = SpareEntry::new(data, Size::new(width, height));
                    scene.scene_widget.set_content(entry, Stride::new(stride.max(0) as u32));
                    // Stretch the fresh texture over the allocation
                    // until sizes agree.
                    let (w, h) = (scene.scene_widget.width() as f32, scene.scene_widget.height() as f32);
                    if width > 0 && height > 0 && w > 0.0 && h > 0.0 {
                        scene
                            .scene_widget
                            .set_transform(&gsk::Transform::new().scale(w / width as f32, h / height as f32));
                    }
                }
            }
        });
    }

    /// The frame-clock driver: re-lays the board on size changes,
    /// steps the engine, applies events, submits the repaint.
    fn install_tick(self: &Rc<Self>) {
        let scene = self.clone();
        self.scene_widget.add_tick_callback(move |_, _clock| {
            let now = Instant::now();
            let dt = now.saturating_duration_since(scene.last_step.get()).min(MAX_FRAME_DT);
            let size = Vec2::<Pixels>::new(f64::from(scene.scene_widget.width()), f64::from(scene.scene_widget.height()));
            if size.x <= 0.0 || size.y <= 0.0 || scene.occluded.get() {
                return ControlFlow::Continue;
            }
            scene.sync_window_transparent();
            let (events, phase, generation, step_took) = {
                let mut engine = scene.engine.borrow_mut();
                if size != scene.surface_size.get() {
                    scene.surface_size.set(size);
                    scene.needs_frame.set(true);
                    engine.resize(size);
                }
                // The sim always steps - title and game over just
                // idle their actors, but the banner carousel and
                // its orbit around the stage animate off the clock.
                let step_start = Instant::now();
                let events = engine.step(dt);
                (events, engine.phase(), engine.generation(), step_start.elapsed())
            };
            scene.last_step.set(now);
            scene.metrics.borrow_mut().record_step(step_took);
            // A card pick rewires the inputs - the daemon bridge
            // spawns or aborts to match.
            let input_mode = scene.input_mode.get();
            if input_mode != scene.input_applied.get() {
                scene.input_applied.set(input_mode);
                scene.apply_input_mode(input_mode);
            }
            for event in events {
                scene.apply_event(event);
            }
            // A fresh run folds the menu card; a phase change asks
            // the music for its track - a repeat request is a no-op.
            let from = scene.last_phase.replace(phase);
            if from != GamePhase::Playing && phase == GamePhase::Playing {
                scene.handles.fold_menu();
            }
            if from != phase
                && let Some(sounds) = scene.sounds.borrow().as_ref()
            {
                sounds.set_music(MusicTrack::of_phase(phase));
            }
            // The repaint cadence caps below the panel's vsync - the
            // sim steps every tick, the expensive side (stash,
            // raster job, texture upload) snaps to the nearest slot.
            let limiter_passed = scene.tick_limiter.acquire();
            let now = Instant::now();
            let tick_dt = scene
                .previous_tick
                .replace(Some(now))
                .map(|prev| now.saturating_duration_since(prev))
                .unwrap_or_default();
            let since_tick = scene
                .last_executed_tick
                .get()
                .map(|prev| now.saturating_duration_since(prev))
                .unwrap_or(Duration::MAX);
            let frame_due = limiter_passed || since_tick + tick_dt / 2 >= scene.tick_limiter.rate().frame_budget();
            // A new frame is worth a submit only when the sim's
            // revision moved or a pick forced one - an idle board
            // sends nothing at all.
            let dirty = scene.last_generation.get() != generation || scene.needs_frame.get();
            if dirty && frame_due {
                scene.last_generation.set(generation);
                scene.needs_frame.set(false);
                scene.last_executed_tick.set(Some(now));
                scene.submit_frame(size);
            }
            ControlFlow::Continue
        });
    }

    /// Submits one frame: refreshes the maze reference on spec
    /// change, stashes the snapshot for the overlay and sends the
    /// static repaint job when its key moved.
    fn submit_frame(&self, size: Vec2<Pixels>) {
        let engine = self.engine.borrow();
        // A level switch rebuilt the maze - the stash and the static
        // raster follow it.
        if self.maze.borrow().spec() != engine.maze().spec() {
            *self.maze.borrow_mut() = Arc::new(engine.maze().clone());
        }
        let arena = *engine.arena();
        let snapshot = engine.snapshot();
        let maze = self.maze.borrow().clone();
        let dots = maze.dots().iter().map(|dot| arena.edge_position(&maze, dot.edge, dot.t)).collect();
        *self.stash.borrow_mut() = Some(Stashed {
            snapshot,
            maze: maze.clone(),
            arena,
            dots,
            troll_hair: engine.config().troll_hair == TrollHair::On,
        });
        self.scene_widget.queue_draw();
        // The static layer re-rasterizes only when its key changes -
        // a resize, a level switch or a paint pick.
        let key = StaticKey {
            extent: size,
            arena,
            spec: maze.spec(),
            wall_fraction: engine.config().wall_fraction,
            opacity: self.background_opacity.get(),
        };
        if self.last_static_key.borrow().as_ref() != Some(&key) {
            *self.last_static_key.borrow_mut() = Some(key);
            let job = raster::StaticJob {
                key,
                maze,
                arena,
                submitted_at: Instant::now(),
            };
            // A busy worker drops this repaint - the next key change
            // or the next frame submits again.
            if self.render_tx.try_send(job).is_err() {
                *self.last_static_key.borrow_mut() = None;
            }
        }
    }

    /// The touch/mouse controller on the scene widget - the events
    /// are dropped while `Tangibles`-only mode is picked.
    fn install_touch(self: &Rc<Self>) {
        let scene = self.clone();
        let controller = EventControllerLegacy::new();
        controller.connect_event(move |_, event| {
            if scene.input_mode.get() == InputMode::Tangibles {
                return Propagation::Proceed;
            }
            let handler_start = Instant::now();
            // GDK stamps events on CLOCK_MONOTONIC like glib's
            // monotonic clock - the difference is the queue wait the
            // event sat through before we saw it. Synthesized events
            // carry a zero timestamp; the `u32` millisecond stamp
            // wraps after ~49.7 days, so subtract wrapping too.
            let event_age = (event.time() != 0)
                .then(|| {
                    let now_ms = glib::monotonic_time().max(0) as u64 / 1000;
                    let age = now_ms.wrapping_sub(u64::from(event.time())) & 0xFFFF_FFFF;
                    (age < 60_000).then(|| Duration::from_millis(age))
                })
                .flatten();
            scene.touches.borrow_mut().handle(event, &mut scene.engine.borrow_mut());
            scene.metrics.borrow_mut().record_input(event_age, handler_start.elapsed());
            // A press or a new lead changes the picture even while
            // the world sleeps.
            scene.needs_frame.set(true);
            Propagation::Proceed
        });
        self.scene_widget.add_controller(controller);
    }

    /// Arrow keys steer like an arcade stick; `Space`/`Return`
    /// press-start. A desktop debug path next to touch - the keys
    /// are dropped while `Tangibles`-only mode is picked.
    fn install_keys(self: &Rc<Self>) {
        let scene = self.clone();
        let keys = gtk4::EventControllerKey::new();
        keys.connect_key_pressed(move |_, key, _, _| {
            if scene.input_mode.get() == InputMode::Tangibles {
                return gtk4::glib::Propagation::Proceed;
            }
            let direction = match key {
                gdk::Key::Left => Some(Vec2::<Pixels>::new(-1.0, 0.0)),
                gdk::Key::Right => Some(Vec2::<Pixels>::new(1.0, 0.0)),
                gdk::Key::Up => Some(Vec2::<Pixels>::new(0.0, -1.0)),
                gdk::Key::Down => Some(Vec2::<Pixels>::new(0.0, 1.0)),
                _ => None,
            };
            let mut engine = scene.engine.borrow_mut();
            match (key, direction) {
                (_, Some(direction)) => {
                    engine.steer(direction);
                    scene.needs_frame.set(true);
                    gtk4::glib::Propagation::Stop
                }
                (gdk::Key::space | gdk::Key::Return | gdk::Key::KP_Enter, None) => {
                    let events = engine.press();
                    drop(engine);
                    for event in events {
                        scene.apply_event(event);
                    }
                    scene.needs_frame.set(true);
                    gtk4::glib::Propagation::Stop
                }
                _ => gtk4::glib::Propagation::Proceed,
            }
        });
        self.window.add_controller(keys);
    }

    /// The tangible bridge: spawns the daemon client thread and
    /// polls its channel on the main context. Touch stays active
    /// alongside in `Auto` mode - last steer wins.
    fn install_tangibles(self: &Rc<Self>) {
        let receiver = parcman_tangibles::spawn(Endpoint::resolve(self.endpoint.clone()));
        let scene = self.clone();
        let handle = glib::MainContext::default().spawn_local(async move {
            while let Ok(message) = receiver.recv().await {
                let extent = Vec2::<Pixels>::new(f64::from(scene.scene_widget.width()), f64::from(scene.scene_widget.height()));
                {
                    let mut engine = scene.engine.borrow_mut();
                    scene.tangibles.borrow_mut().handle(&message, extent, &mut engine);
                }
                scene.needs_frame.set(true);
                let connected = scene.tangibles.borrow().connected();
                scene
                    .handles
                    .status
                    .set_text_i18n(l10n(), if connected { Labels::InputTangibles } else { Labels::DaemonOffline });
            }
        });
        *self.tangibles_handle.borrow_mut() = Some(handle);
    }

    /// Applies a picked input mode: touch/keys just gate on the
    /// cell, the tangible bridge is spawned or aborted to match -
    /// aborting the consumer drops its receiver, which ends the
    /// daemon thread.
    fn apply_input_mode(self: &Rc<Self>, mode: InputMode) {
        match mode {
            InputMode::Touch => {
                if let Some(handle) = self.tangibles_handle.borrow_mut().take() {
                    handle.abort();
                }
                self.handles.status.set_text_i18n(l10n(), Labels::InputTouch);
            }
            InputMode::Auto | InputMode::Tangibles => {
                if self.tangibles_handle.borrow().is_none() {
                    self.install_tangibles();
                }
            }
        }
    }

    /// One engine event's side effects: the score refresh, the cue
    /// and the log line.
    fn apply_event(&self, event: GameEvent) {
        let sounds = self.sounds.borrow();
        match event {
            GameEvent::DotEaten { .. } => {
                if let Some(sounds) = sounds.as_ref() {
                    sounds.dot();
                }
                self.handles.refresh_score(&self.engine.borrow());
            }
            GameEvent::EnergizerEaten { .. } => {
                if let Some(sounds) = sounds.as_ref() {
                    sounds.energizer();
                }
                self.handles.refresh_score(&self.engine.borrow());
            }
            GameEvent::GhostEaten { .. } => {
                if let Some(sounds) = sounds.as_ref() {
                    sounds.ghost_eaten();
                }
                self.handles.refresh_score(&self.engine.borrow());
            }
            GameEvent::ExtraLife { .. } => {
                if let Some(sounds) = sounds.as_ref() {
                    sounds.extra_life();
                }
                self.handles.refresh_score(&self.engine.borrow());
            }
            GameEvent::PacmanCaught { lives } => {
                debug!(%lives, "pacman caught");
                if let Some(sounds) = sounds.as_ref() {
                    sounds.pacman_caught();
                }
                self.handles.refresh_score(&self.engine.borrow());
            }
            GameEvent::LevelCleared { level } => {
                debug!(%level, "level cleared");
                if let Some(sounds) = sounds.as_ref() {
                    sounds.level_cleared();
                }
            }
            GameEvent::GameOver { score } => {
                debug!(%score, "game over");
                if let Some(sounds) = sounds.as_ref() {
                    sounds.game_over();
                }
                self.handles.refresh_score(&self.engine.borrow());
                // The run's score is final - persist the record.
                (self.persist)();
            }
            GameEvent::Readied | GameEvent::RunRestarted => {
                self.handles.refresh_score(&self.engine.borrow());
            }
        }
    }

    /// Keeps the window's transparent class in sync with the
    /// backdrop alpha - an opaque theme background would sit under
    /// the dimmed board and hide the desktop.
    fn sync_window_transparent(&self) {
        let transparent = self.background_opacity.get() < Alpha::OPAQUE;
        if self.window.has_css_class("transparent-window") == transparent {
            return;
        }
        if transparent {
            self.window.add_css_class("transparent-window");
        } else {
            self.window.remove_css_class("transparent-window");
        }
    }

    /// The minimize/hide hook: occluded surfaces freeze the
    /// simulation until they come back.
    fn install_occlusion(self: &Rc<Self>) {
        if let Some(surface) = self.window.surface() {
            let occluded = self.occluded.clone();
            surface.connect_notify_local(Some("state"), move |surface, _| {
                let state = surface
                    .downcast_ref::<Toplevel>()
                    .map(|toplevel| toplevel.state())
                    .unwrap_or_else(ToplevelState::empty);
                occluded.set(state.contains(ToplevelState::MINIMIZED));
            });
        }
    }
}
