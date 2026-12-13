//! `L10n` - the crate's few user-facing strings, localized through
//! Fluent (English and German).

use fluent_bundle::FluentArgs;
use fluent_bundle::FluentResource;
use fluent_bundle::concurrent::FluentBundle;
use std::sync::OnceLock;
use unic_langid::langid;

static L10N: OnceLock<L10n> = OnceLock::new();

/// Localization for the few user-facing strings owned by this crate.
///
/// The locale is resolved once from `LANGUAGE`/`LANG`; unknown keys
/// fall back to the key itself.
pub struct L10n {
    bundle: FluentBundle<FluentResource>,
}

impl L10n {
    fn new() -> Self {
        let german = std::env::var("LANGUAGE")
            .or_else(|_| std::env::var("LANG"))
            .map(|value| value.starts_with("de"))
            .unwrap_or(false);
        let source = if german {
            include_str!("../i18n/de/main.ftl")
        } else {
            include_str!("../i18n/en/main.ftl")
        };
        let locale = if german { langid!("de") } else { langid!("en") };
        let mut bundle = FluentBundle::new_concurrent(vec![locale]);
        // No FSI/PDI isolation marks around interpolated args -
        // cairo has no glyphs for U+2068/69 and draws them as
        // "No Glyph" boxes; the UI is strictly LTR anyway.
        bundle.set_use_isolating(false);
        if let Ok(resource) = FluentResource::try_new(source.to_string()) {
            let _ = bundle.add_resource(resource);
        }
        Self { bundle }
    }

    /// Returns the localized message for `id`, or `id` itself as fallback.
    pub fn message(&self, id: &str) -> String {
        self.message_with(id, None)
    }

    /// Returns the localized message for `id` with Fluent
    /// arguments, or `id` itself as fallback.
    pub fn message_with(&self, id: &str, args: Option<&FluentArgs>) -> String {
        let mut errors = Vec::new();
        self.bundle
            .get_message(id)
            .and_then(|message| message.value())
            .map(|pattern| self.bundle.format_pattern(pattern, args, &mut errors).into_owned())
            .unwrap_or_else(|| id.to_string())
    }
}

/// Returns the process-wide localization instance.
pub(crate) fn l10n() -> &'static L10n {
    L10N.get_or_init(L10n::new)
}

#[cfg(test)]
mod tests {
    use super::*;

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
