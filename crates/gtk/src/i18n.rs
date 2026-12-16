//! `L10n` - the crate's few user-facing strings, localized through
//! Fluent (English and German).
//!
//! No FSI/PDI isolation marks around interpolated args - cairo has
//! no glyphs for U+2068/69 and draws them as "No Glyph" boxes; the
//! UI is strictly LTR anyway.

smearor_commons_i18n::l10n_catalog! {
    isolating: false,
    ("en", include_str!("../i18n/en/main.ftl")),
    ("de", include_str!("../i18n/de/main.ftl")),
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_i18n::FluentArgs;

    /// Interpolated messages carry no bidi isolation marks - cairo
    /// draws U+2068/69 as "No Glyph" boxes.
    #[test]
    fn formatted_args_are_plain_text() {
        let mut args = FluentArgs::new();
        args.set("score", "123");
        let message = l10n().message_with("score-label", Some(&args));
        assert!(message.contains("123"));
        assert!(!message.contains(['\u{2068}', '\u{2069}', '\u{200E}', '\u{200F}']));
    }
}
