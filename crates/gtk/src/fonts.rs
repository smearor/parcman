//! The Metropolis typeface - the design system's sans font -
//! embedded and registered with fontconfig so the cairo board text
//! and the card's Pango widgets resolve the same family.

use std::ffi::CString;
use std::ffi::c_void;
use std::fs;
use tracing::warn;

/// The embedded weights - regular for card text, medium and bold
/// for the rendered board text.
const FONTS: &[(&str, &[u8])] = &[
    ("Metropolis-Regular.otf", include_bytes!("../assets/fonts/Metropolis-Regular.otf")),
    ("Metropolis-Medium.otf", include_bytes!("../assets/fonts/Metropolis-Medium.otf")),
    ("Metropolis-Bold.otf", include_bytes!("../assets/fonts/Metropolis-Bold.otf")),
];

// Pango already links fontconfig into the process - registering
// an app-local font file with the current config is two calls.
#[link(name = "fontconfig")]
unsafe extern "C" {
    fn FcConfigGetCurrent() -> *mut c_void;
    fn FcConfigAppFontAddFile(config: *mut c_void, file: *const i8) -> i32;
}

/// Extracts the embedded fonts into the cache dir and registers
/// them with fontconfig - `Metropolis` then resolves for cairo's
/// toy text API and for Pango widgets. Every step fails soft:
/// without the family the text falls back to the theme font.
pub fn install() {
    let dir = gtk4::glib::user_cache_dir().join("parcman").join("fonts");
    if let Err(error) = fs::create_dir_all(&dir) {
        warn!(%error, "font cache dir unavailable - text falls back to the theme font");
        return;
    }
    let config = unsafe { FcConfigGetCurrent() };
    if config.is_null() {
        warn!("no fontconfig config - text falls back to the theme font");
        return;
    }
    for (name, bytes) in FONTS {
        let path = dir.join(name);
        let stale = fs::metadata(&path).map(|meta| meta.len() != bytes.len() as u64).unwrap_or(true);
        if stale && let Err(error) = fs::write(&path, bytes) {
            warn!(%error, %name, "font extraction failed");
            continue;
        }
        let Ok(path_str) = CString::new(path.to_string_lossy().into_owned()) else {
            continue;
        };
        if unsafe { FcConfigAppFontAddFile(config, path_str.as_ptr()) } == 0 {
            warn!(%name, "fontconfig refused the font");
        }
    }
}
