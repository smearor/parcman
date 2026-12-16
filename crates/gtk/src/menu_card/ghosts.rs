//! The ghosts tab: the hunters' count, portals and speed plus the
//! ghost-directed touch powers - grip, decoy and flick.

use crate::labels::Labels;
use crate::menu_card::CardShared;
use crate::menu_card::PowerSetter;
use crate::menu_card::power_setter;
use gtk4::Box;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::prelude::*;
use parcman_engine::ParcmanEngine;
use parcman_model::GhostFlick;
use parcman_model::GhostHold;
use parcman_model::GhostLure;
use parcman_model::GhostPortals;
use smearor_commons_geometry::Fraction;
use std::cell::RefCell;
use std::rc::Rc;

/// The ghosts tab's page.
pub(crate) fn ghosts_page(engine: Rc<RefCell<ParcmanEngine>>, shared: &Rc<CardShared>) -> Widget {
    let page = Box::new(Orientation::Vertical, 8);
    page.set_margin_top(8);
    page.set_margin_bottom(8);

    let count_options = ["1", "2", "3", "4"].map(String::from);
    page.append(&super::toggle_group(
        Labels::GhostCount,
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

    let portal_options = GhostPortals::ALL;
    let portal_index = engine.borrow().config().ghost_portals.index();
    page.append(&super::toggle_group(Labels::GhostPortals, &portal_options, portal_index, {
        let engine = engine.clone();
        let shared = shared.clone();
        move |index| {
            engine.borrow_mut().update_config(|config| config.ghost_portals = GhostPortals::at(index));
            shared.needs_frame.set(true);
            (shared.persist)();
        }
    }));

    // The ghost-directed touch powers - beginner assists and
    // mischief, all off by default.
    let power_options = [Labels::PortalOff, Labels::PortalOn];
    let powers: [(Labels, PowerSetter); 3] = [
        (Labels::PowerHold, power_setter(|config, index| config.ghost_hold = GhostHold::at(index))),
        (Labels::PowerLure, power_setter(|config, index| config.ghost_lure = GhostLure::at(index))),
        (Labels::PowerFlick, power_setter(|config, index| config.ghost_flick = GhostFlick::at(index))),
    ];
    let power_indices = [
        engine.borrow().config().ghost_hold.index(),
        engine.borrow().config().ghost_lure.index(),
        engine.borrow().config().ghost_flick.index(),
    ];
    for ((key, set), initial) in powers.into_iter().zip(power_indices) {
        page.append(&super::toggle_group(key, &power_options, initial, {
            let engine = engine.clone();
            let shared = shared.clone();
            move |index| {
                engine.borrow_mut().update_config(|config| set(config, index));
                shared.needs_frame.set(true);
                (shared.persist)();
            }
        }));
    }

    // The versus bench: an eaten player ghost sits the level out.
    let sitout_options = [Labels::PortalOff, Labels::PortalOn];
    page.append(&super::toggle_group(Labels::VsSitOut, &sitout_options, engine.borrow().config().vs_sit_out.index(), {
        let engine = engine.clone();
        let shared = shared.clone();
        move |index| {
            engine
                .borrow_mut()
                .update_config(|config| config.vs_sit_out = parcman_model::VsSitOut::at(index));
            shared.needs_frame.set(true);
            (shared.persist)();
        }
    }));

    page.append(&super::slider(Labels::SpeedGhost, 0.4..=2.0, engine.borrow().config().ghost_speed_factor.as_f64(), {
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
