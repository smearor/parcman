//! `parcman`: the pacman clone for the Smearor smart desk.
//!
//! Parses the command line, initializes tracing and hands over to
//! the GTK scene - the engine steps on the frame clock, no daemon
//! needed. The labyrinth is circular: concentric ring corridors cut
//! by radial spokes.

use clap::Parser;
use parcman_gtk::GuiOptions;
use parcman_gtk::InputMode;
use parcman_gtk::run_gui;
use smearor_commons_color::Alpha;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Size;
use smearor_commons_layer::SmearorLayer;
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

/// `parcman` command line arguments.
#[derive(Debug, Parser)]
#[command(name = "parcman", version, about = "Pacman on a circular labyrinth, for the Smearor smart desk")]
pub struct Args {
    /// Present as a layer-shell surface on this layer instead of a
    /// regular window.
    #[arg(long, value_name = "background|bottom|top|overlay")]
    pub layer: Option<SmearorLayer>,
    /// Which inputs may steer pacman: touch on the board, tangible
    /// objects from the daemon, or both.
    #[arg(long, value_name = "auto|touch|tangibles")]
    pub input: Option<InputMode>,
    /// Multiply pacman's speed by this factor.
    #[arg(long, value_name = "FACTOR")]
    pub pacman_speed_factor: Option<f64>,
    /// Multiply the ghosts' speed by this factor.
    #[arg(long, value_name = "FACTOR")]
    pub ghost_speed_factor: Option<f64>,
    /// Backdrop and board opacity - `1.0` is an opaque board, lower
    /// values let the desktop show through.
    #[arg(long, value_name = "ALPHA", default_value_t = 1.0)]
    pub background_opacity: f64,
    /// Tangible-objects daemon GraphQL endpoint - defaults to
    /// `TANGIBLE_ENDPOINT`, `client.toml` or `http://127.0.0.1:8080/graphql`.
    #[arg(long, value_name = "URL")]
    pub endpoint: Option<String>,
    /// Directory of `.flac` sound cues - a file of a cue's name
    /// overrides the embedded sample.
    #[arg(long, value_name = "DIR")]
    pub assets: Option<PathBuf>,
    /// Window width when not running as a layer-shell surface.
    #[arg(long, value_name = "PX", default_value_t = 1080)]
    pub width: i32,
    /// Window height when not running as a layer-shell surface.
    #[arg(long, value_name = "PX", default_value_t = 1080)]
    pub height: i32,
}

fn main() -> miette::Result<()> {
    // Console logs follow RUST_LOG; a missing variable defaults to
    // the crate's info level.
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("parcman=info")))
        .init();
    let args = Args::parse();
    let options = GuiOptions {
        layer: args.layer,
        input: args.input,
        pacman_speed_factor: args.pacman_speed_factor.map(Fraction::new),
        ghost_speed_factor: args.ghost_speed_factor.map(Fraction::new),
        background_opacity: Alpha::new(args.background_opacity),
        endpoint: args.endpoint,
        assets: args.assets,
        window_size: Size::new(args.width, args.height),
    };
    run_gui(options)
}
