//! The Metropolis typeface - the design system's sans font -
//! embedded and registered with fontconfig so the cairo board text
//! and the card's Pango widgets resolve the same family.

/// The embedded weights - regular for card text, medium and bold
/// for the rendered board text.
const FONTS: &[(&str, &[u8])] = &[
    ("Metropolis-Regular.otf", include_bytes!("../assets/fonts/Metropolis-Regular.otf")),
    ("Metropolis-Medium.otf", include_bytes!("../assets/fonts/Metropolis-Medium.otf")),
    ("Metropolis-Bold.otf", include_bytes!("../assets/fonts/Metropolis-Bold.otf")),
];

/// Extracts the embedded fonts into the cache dir and registers
/// them with fontconfig - `Metropolis` then resolves for cairo's
/// toy text API and for Pango widgets.
pub fn install() {
    let dir = gtk4::glib::user_cache_dir().join("parcman").join("fonts");
    smearor_commons_font::install(&dir, FONTS);
}
