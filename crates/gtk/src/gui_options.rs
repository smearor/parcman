//! [`GuiOptions`] - how the game's surface presents.

use crate::InputMode;
use smearor_commons_color::Alpha;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Size;
use smearor_commons_layer::SmearorLayer;
use std::path::PathBuf;

/// How the game's window presents and which inputs are active.
#[derive(Debug, Clone)]
pub struct GuiOptions {
    /// Run as a full-surface layer-shell surface on this layer
    /// instead of a regular window: background, bottom, top or
    /// overlay.
    pub layer: Option<SmearorLayer>,
    /// Which input steers pacman - `None` keeps the persisted pick.
    pub input: Option<InputMode>,
    /// Backdrop and board opacity - opaque covers fully, lower
    /// values let the desktop show through.
    pub background_opacity: Alpha,
    /// Global pacman speed factor - `None` keeps the tuned `1.0`.
    pub pacman_speed_factor: Option<Fraction>,
    /// Global ghost speed factor - `None` keeps the tuned `1.0`.
    pub ghost_speed_factor: Option<Fraction>,
    /// Explicit tangible-objects daemon endpoint - `None` resolves
    /// through flag/env/`client.toml`/default in the client crate.
    pub endpoint: Option<String>,
    /// Directory of `.flac` sound cues - a file of a cue's name
    /// overrides the embedded sample, `None` keeps the embedded
    /// set.
    pub assets: Option<PathBuf>,
    /// The default window size when not running as a layer-shell
    /// surface.
    pub window_size: Size<i32>,
}

impl Default for GuiOptions {
    /// Windowed 1080x1080, auto input, default endpoint.
    fn default() -> Self {
        Self {
            layer: None,
            input: None,
            background_opacity: Alpha::OPAQUE,
            pacman_speed_factor: None,
            ghost_speed_factor: None,
            endpoint: None,
            assets: None,
            window_size: Size::new(1080, 1080),
        }
    }
}
