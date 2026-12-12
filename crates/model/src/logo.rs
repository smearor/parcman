//! [`render_parcman_svg`] - the animated parcman logo as SVG markup.
//!
//! Parcman is *pacman* plus *arc*: a pacman chomping a bite out of
//! the labyrinth's ring. The logo shows him mid-snack - jaws
//! chomping, troll hair wobbling, an energizer pellet drifting into
//! his mouth - wrapped in the celestial-blue arc. The hair wears any
//! [`AccentColor`]; the arc can be hidden for tight spaces.
//!
//! Both parameters are baked into the document: no scripts, no CSS
//! custom properties, so the output renders identically as `<img>`,
//! favicon, app icon or inside librsvg-based consumers like GTK.

use crate::AccentColor;

/// Renders the animated parcman logo as a standalone `512x560` SVG
/// document.
///
/// `hair_color` dyes the troll hair in one of the five Smearor
/// accents. `show_arc` toggles the celestial-blue ring around
/// pacman - hidden via `display="none"`, so both variants share the
/// same document shape.
pub fn render_parcman_svg(hair_color: AccentColor, show_arc: bool) -> String {
    LOGO_SVG
        .replace("@hair-color@", hair_color.as_hex())
        .replace("@arc-display@", if show_arc { "inline" } else { "none" })
}

/// The logo's SVG template - `logo.svg` holds `@hair-color@` and
/// `@arc-display@` placeholders so the artwork stays a verbatim,
/// hand-editable SVG file.
const LOGO_SVG: &str = include_str!("logo.svg");

#[cfg(test)]
mod tests {
    use super::render_parcman_svg;
    use crate::AccentColor;

    #[test]
    fn bakes_the_hair_color_into_the_fill() {
        for accent in AccentColor::ALL {
            let svg = render_parcman_svg(accent, true);
            assert!(svg.contains(&format!("fill=\"{}\"", accent.as_hex())));
        }
    }

    #[test]
    fn toggles_the_arc_display() {
        assert!(render_parcman_svg(AccentColor::MexicanPink, true).contains("display=\"inline\""));
        assert!(render_parcman_svg(AccentColor::MexicanPink, false).contains("display=\"none\""));
    }

    #[test]
    fn renders_without_scripts_or_custom_properties() {
        let svg = render_parcman_svg(AccentColor::Malachite, true);
        assert!(!svg.contains("<script"));
        assert!(!svg.contains("var("));
    }
}
