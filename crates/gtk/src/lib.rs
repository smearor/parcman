//! `parcman-gtk` - the GTK4 frontend of the parcman game.
//!
//! [`run_gui`] builds the scene: a [`FloatingBoard`] whose content is
//! a [`CachedScene`] painting the circular labyrinth, a menu card on
//! the board and the input wiring - multi-touch steering plus an
//! optional `parcman-tangibles` bridge. The engine steps on the frame
//! clock; the static maze rasterizes once per cache key on a worker
//! thread while the dynamic actors ride GSK nodes in the scene's
//! overlay.
//!
//! [`FloatingBoard`]: floating_board::FloatingBoard
//! [`CachedScene`]: smearor_commons_drawing::CachedScene

mod gui_options;
mod i18n;
mod input_mode;
mod labels;
mod maze_paint;
mod menu_card;
mod metrics;
mod music;
mod nodes;
mod palette;
mod raster;
mod scene;
mod settings;
mod sound;
mod static_key;
mod tangible_input;
mod touch_input;

pub use gui_options::GuiOptions;
pub use input_mode::InputMode;

use gtk4::Application;
use gtk4::prelude::*;
use miette::IntoDiagnostic;

/// The default GApplication id - `PARCMAN_APP_ID` overrides it so a
/// second instance can run side by side.
const DEFAULT_APP_ID: &str = "io.smearor.parcman";

/// The app's font palette - Metropolis (regular/medium/bold) for
/// card widgets, Sniglet for board text.
const FONTS: smearor_commons_font::EmbeddedFonts = smearor_commons_font::EmbeddedFonts::new(&[
    metropolis::METROPOLIS_REGULAR,
    metropolis::METROPOLIS_MEDIUM,
    metropolis::METROPOLIS_BOLD,
    bungee::BUNGEE_OUTLINE,
    sniglet::SNIGLET_REGULAR,
]);

/// Runs the GTK application: builds the [`scene::Scene`] on
/// `activate` and enters the main loop until the window closes.
/// GTK init failure is returned, not exited - a session without a
/// display must not take the process down.
pub fn run_gui(options: GuiOptions) -> miette::Result<()> {
    // No display, no GUI: GTK reports init failure here, and widget
    // construction would segfault on a NULL display inside libgtk.
    gtk4::init().into_diagnostic()?;
    let app_id = std::env::var("PARCMAN_APP_ID").unwrap_or_else(|_| DEFAULT_APP_ID.to_string());
    let application = Application::new(Some(app_id.as_str()), Default::default());
    application.connect_activate(move |application| {
        scene::Scene::build(application, &options);
    });
    // `run` would feed the raw argv to GApplication, which rejects
    // unknown arguments - clap already consumed them, so GTK sees
    // just the program name.
    let program = std::env::args().next().unwrap_or_default();
    application.run_with_args(&[program]);
    Ok(())
}
