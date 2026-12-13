//! [`MenuHandles`] - the live handles the scene needs.

use crate::i18n::l10n;
use floating_board::Card;
use fluent_bundle::FluentArgs;
use gtk4::Label;
use parcman_engine::ParcmanEngine;

/// The live handles the scene needs - score refresh, status text
/// and folding control.
pub struct MenuHandles {
    /// The score display inside the card.
    pub score: Label,
    /// The input/daemon status line.
    pub status: Label,
    /// The card itself - folded when a run starts.
    card: Option<Card>,
}

impl MenuHandles {
    /// A fresh card with the given live labels.
    pub fn new(score: Label, status: Label, card: Option<Card>) -> Self {
        Self { score, status, card }
    }

    /// Refreshes the score label from the engine.
    pub fn refresh_score(&self, engine: &ParcmanEngine) {
        let mut args = FluentArgs::new();
        args.set("score", engine.score().value());
        self.score
            .set_markup(&format!("<big><b>{}</b></big>", l10n().message_with("score-label", Some(&args))));
    }

    /// Folds the card down to its FAB - called when a run starts.
    pub fn fold_menu(&self) {
        if let Some(card) = &self.card {
            card.set_folded(true);
        }
    }
}
