//! The fine-tuning tab: looks and boarding assists - the troll
//! hair, the dead reset and the board-directed touch powers.

use crate::i18n::l10n;
use crate::menu_card::CardShared;
use crate::menu_card::PowerSetter;
use crate::menu_card::power_setter;
use gtk4::Box;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::prelude::*;
use parcman_engine::ParcmanEngine;
use parcman_model::BoardRotate;
use parcman_model::DeadReset;
use parcman_model::RouteDrawing;
use parcman_model::SlowMotion;
use parcman_model::TouchPortal;
use parcman_model::TrollHair;
use std::cell::RefCell;
use std::rc::Rc;

/// The fine-tuning tab's page.
pub(crate) fn tuning_page(engine: Rc<RefCell<ParcmanEngine>>, shared: &Rc<CardShared>) -> Widget {
    let page = Box::new(Orientation::Vertical, 8);
    page.set_margin_top(8);
    page.set_margin_bottom(8);

    let hair_options = [l10n().message("portal-off"), l10n().message("portal-on")];
    let hair_index = engine.borrow().config().troll_hair.index();
    page.append(&super::toggle_group(&l10n().message("ghost-hair"), &hair_options, hair_index, {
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
    page.append(&super::toggle_group(&l10n().message("dead-reset"), &reset_options, reset_index, {
        let engine = engine.clone();
        let shared = shared.clone();
        move |index| {
            engine.borrow_mut().update_config(|config| config.dead_reset = DeadReset::at(index));
            shared.needs_frame.set(true);
            (shared.persist)();
        }
    }));

    // The board-directed touch powers - beginner assists and
    // mischief, all off by default.
    let power_options = [l10n().message("portal-off"), l10n().message("portal-on")];
    let powers: [(&str, PowerSetter); 4] = [
        ("power-route", power_setter(|config, index| config.route_drawing = RouteDrawing::at(index))),
        ("power-portal", power_setter(|config, index| config.touch_portal = TouchPortal::at(index))),
        ("power-spin", power_setter(|config, index| config.board_rotate = BoardRotate::at(index))),
        ("power-slowmo", power_setter(|config, index| config.slow_motion = SlowMotion::at(index))),
    ];
    let power_indices = [
        engine.borrow().config().route_drawing.index(),
        engine.borrow().config().touch_portal.index(),
        engine.borrow().config().board_rotate.index(),
        engine.borrow().config().slow_motion.index(),
    ];
    for ((key, set), initial) in powers.into_iter().zip(power_indices) {
        page.append(&super::toggle_group(&l10n().message(key), &power_options, initial, {
            let engine = engine.clone();
            let shared = shared.clone();
            move |index| {
                engine.borrow_mut().update_config(|config| set(config, index));
                shared.needs_frame.set(true);
                (shared.persist)();
            }
        }));
    }

    page.upcast()
}
