//! The menu card - score, status and the game sliders on a foldable
//! [`FloatingBoard`] card.

mod card_shared;
mod menu_handles;
mod sound;

pub use card_shared::CardShared;
pub use menu_handles::MenuHandles;

use crate::InputMode;
use crate::i18n::l10n;
use floating_board::BoundsMode;
use floating_board::Card;
use floating_board::CardAnchor;
use floating_board::CardConfig;
use floating_board::CardFoldAnimation;
use floating_board::CardId;
use floating_board::DragHandle;
use floating_board::FloatingBoard;
use gtk4::Box;
use gtk4::Button;
use gtk4::Label;
use gtk4::Notebook;
use gtk4::Orientation;
use gtk4::Scale;
use gtk4::ToggleButton;
use gtk4::Widget;
use gtk4::prelude::*;
use parcman_engine::ParcmanEngine;
use parcman_model::DeadReset;
use parcman_model::GhostPortals;
use parcman_model::TrollHair;
use smearor_commons_color::Alpha;
use smearor_commons_geometry::Fraction;
use std::cell::RefCell;
use std::rc::Rc;
use tracing::warn;

/// Builds the menu card on `board` and returns the live handles.
pub fn build(board: &FloatingBoard, engine: Rc<RefCell<ParcmanEngine>>, shared: Rc<CardShared>) -> MenuHandles {
    let content = Box::new(Orientation::Vertical, 8);
    content.set_margin_top(8);
    content.set_margin_bottom(8);
    content.set_margin_start(12);
    content.set_margin_end(12);

    let score = Label::new(None);
    content.append(&score);

    let status = Label::new(Some(&l10n().message("input-touch")));
    content.append(&status);

    let notebook = Notebook::new();
    notebook.append_page(&game_page(engine.clone(), &shared), Some(&Label::new(Some(&l10n().message("tab-game")))));
    notebook.append_page(&display_page(&shared), Some(&Label::new(Some(&l10n().message("tab-display")))));
    notebook.append_page(&sound::sound_page(&shared), Some(&Label::new(Some(&l10n().message("tab-sound")))));
    content.append(&notebook);

    let config = CardConfig {
        title: Some(l10n().message("card-title")),
        position: CardAnchor::TopCenter,
        foldable: true,
        folded_content: Some(folded_button().upcast::<Widget>()),
        // Folded, the whole FAB is the drag source; unfolded, the
        // header strip drags so the controls stay usable.
        drag_handle: DragHandle::WholeCardFolded,
        // The card morphs through a zoom dip into the FAB and back.
        fold_animation: CardFoldAnimation::Shrink,
        closable: true,
        rotatable: true,
        scalable: false,
        // The card always stays fully inside the board - a stray
        // drag cannot push it past the window edge.
        bounds_mode: BoundsMode::Contained,
        ..Default::default()
    };
    let menu_id = board.add_card_with_id("menu", &content, config).unwrap_or_else(|error| {
        warn!(%error, "menu card rejected");
        CardId::new("menu")
    });
    let card = board.card(&menu_id).ok();
    // The card opens as the FAB - the board stays free until a
    // player wants the controls.
    if let Some(card) = &card {
        card.set_folded(true);
    }
    let handles = MenuHandles::new(score, status, card);
    handles.refresh_score(&engine.borrow());
    handles
}

/// The folded card's content: the little FAB button that unfolds
/// the menu.
fn folded_button() -> Button {
    let button = Button::with_label(&l10n().message("card-title"));
    button.add_css_class("parcman-fab");
    button.set_focus_on_click(false);
    button.connect_clicked(|button| {
        if let Some(card) = button.ancestor(Card::static_type()).and_then(|w| w.downcast::<Card>().ok()) {
            card.set_folded(false);
        }
    });
    button
}

/// The game tab: a new-run button and the two speed sliders.
fn game_page(engine: Rc<RefCell<ParcmanEngine>>, shared: &Rc<CardShared>) -> Widget {
    let page = Box::new(Orientation::Vertical, 8);
    page.set_margin_top(8);
    page.set_margin_bottom(8);

    let new_run = Button::with_label(&l10n().message("new-game"));
    new_run.connect_clicked({
        let engine = engine.clone();
        move |_| {
            engine.borrow_mut().restart();
        }
    });
    page.append(&new_run);

    let count_options = ["1", "2", "3", "4"].map(String::from);
    page.append(&toggle_group(
        &l10n().message("ghost-count"),
        &count_options,
        engine.borrow().config().ghost_count.clamped().0.saturating_sub(1) as usize,
        {
            let engine = engine.clone();
            let shared = shared.clone();
            move |index| {
                engine
                    .borrow_mut()
                    .update_config(|config| config.ghost_count = parcman_model::GhostCount((index + 1) as u8));
                shared.needs_frame.set(true);
                (shared.persist)();
            }
        },
    ));

    let portal_options = [l10n().message("portal-off"), l10n().message("portal-on"), l10n().message("portal-dynamic")];
    let portal_index = engine.borrow().config().ghost_portals.index();
    page.append(&toggle_group(&l10n().message("ghost-portals"), &portal_options, portal_index, {
        let engine = engine.clone();
        let shared = shared.clone();
        move |index| {
            engine.borrow_mut().update_config(|config| config.ghost_portals = GhostPortals::at(index));
            shared.needs_frame.set(true);
            (shared.persist)();
        }
    }));

    let hair_options = [l10n().message("portal-off"), l10n().message("portal-on")];
    let hair_index = engine.borrow().config().troll_hair.index();
    page.append(&toggle_group(&l10n().message("ghost-hair"), &hair_options, hair_index, {
        let engine = engine.clone();
        let shared = shared.clone();
        move |index| {
            engine.borrow_mut().update_config(|config| config.troll_hair = TrollHair::at(index));
            shared.needs_frame.set(true);
            (shared.persist)();
        }
    }));

    let reset_options = [l10n().message("reset-house"), l10n().message("reset-field")];
    let reset_index = engine.borrow().config().dead_reset.index();
    page.append(&toggle_group(&l10n().message("dead-reset"), &reset_options, reset_index, {
        let engine = engine.clone();
        let shared = shared.clone();
        move |index| {
            engine.borrow_mut().update_config(|config| config.dead_reset = DeadReset::at(index));
            shared.needs_frame.set(true);
            (shared.persist)();
        }
    }));

    let input_options = [l10n().message("input-auto"), l10n().message("input-touch"), l10n().message("input-tangibles")];
    let input_index = shared.input_mode.get().index();
    page.append(&toggle_group(&l10n().message("input-mode"), &input_options, input_index, {
        let shared = shared.clone();
        move |index| {
            shared.input_mode.set(InputMode::at(index));
            shared.needs_frame.set(true);
            (shared.persist)();
        }
    }));

    page.append(&slider(&l10n().message("speed-pacman"), 0.4..=2.0, engine.borrow().config().pacman_speed_factor.as_f64(), {
        let engine = engine.clone();
        let shared = shared.clone();
        move |value| {
            engine.borrow_mut().update_config(|config| config.pacman_speed_factor = Fraction::new(value));
            shared.needs_frame.set(true);
            (shared.persist)();
        }
    }));
    page.append(&slider(&l10n().message("speed-ghost"), 0.4..=2.0, engine.borrow().config().ghost_speed_factor.as_f64(), {
        let engine = engine.clone();
        let shared = shared.clone();
        move |value| {
            engine.borrow_mut().update_config(|config| config.ghost_speed_factor = Fraction::new(value));
            shared.needs_frame.set(true);
            (shared.persist)();
        }
    }));
    page.upcast()
}

/// The display tab: the backdrop opacity slider.
fn display_page(shared: &Rc<CardShared>) -> Widget {
    let page = Box::new(Orientation::Vertical, 8);
    page.set_margin_top(8);
    page.set_margin_bottom(8);
    page.append(&slider(&l10n().message("backdrop-opacity"), 0.1..=1.0, shared.background_opacity.get().as_f64(), {
        let shared = shared.clone();
        move |value| {
            shared.background_opacity.set(Alpha::new(value));
            shared.needs_frame.set(true);
            (shared.persist)();
        }
    }));
    page.upcast()
}

/// A labeled toggle group of named buttons (linked style) -
/// `on_pick` fires with the activated option's index.
fn toggle_group(label: &str, options: &[String], initial: usize, on_pick: impl Fn(usize) + 'static) -> Widget {
    let row = Box::new(Orientation::Vertical, 2);
    let caption = Label::new(Some(label));
    caption.set_xalign(0.0);
    row.append(&caption);
    let group = Box::new(Orientation::Horizontal, 0);
    group.add_css_class("linked");
    let on_pick = Rc::new(on_pick);
    let mut first: Option<ToggleButton> = None;
    for (index, name) in options.iter().enumerate() {
        let button = ToggleButton::with_label(name);
        if let Some(first) = &first {
            button.set_group(Some(first));
        } else {
            first = Some(button.clone());
        }
        button.set_hexpand(true);
        button.set_active(index == initial);
        button.connect_toggled({
            let on_pick = on_pick.clone();
            move |button| {
                if button.is_active() {
                    on_pick(index);
                }
            }
        });
        group.append(&button);
    }
    row.append(&group);
    row.upcast()
}

/// A labeled slider row calling `on_change` with the new value.
fn slider(label: &str, range: std::ops::RangeInclusive<f64>, initial: f64, on_change: impl Fn(f64) + 'static) -> Widget {
    let row = Box::new(Orientation::Vertical, 2);
    let caption = Label::new(Some(label));
    caption.set_xalign(0.0);
    row.append(&caption);
    let scale = Scale::with_range(Orientation::Horizontal, *range.start(), *range.end(), 0.05);
    scale.set_value(initial);
    scale.set_hexpand(true);
    scale.connect_value_changed(move |scale| on_change(scale.value()));
    row.append(&scale);
    row.upcast()
}
