//! [`CardShared`] - what the card's controls share.

use crate::InputMode;
use crate::sound::SoundControls;
use crate::sound::Sounds;
use smearor_commons_color::Alpha;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

/// What the card's controls share: the opacity cell, the
/// frame-forcing flag, the persist hook and the picked input.
pub struct CardShared {
    /// Backdrop/board opacity - the scene's window class and the
    /// static key read it.
    pub background_opacity: Rc<Cell<Alpha>>,
    /// Forces a repaint while the world is quiet.
    pub needs_frame: Rc<Cell<bool>>,
    /// Persists every card change.
    pub persist: Rc<dyn Fn()>,
    /// The picked input source - the scene's tick re-wires the
    /// controllers when it changes.
    pub input_mode: Rc<Cell<InputMode>>,
    /// The sound tab's cells - voice, switches, volumes.
    pub sound: Rc<SoundControls>,
    /// The live sound sink - sliders and the music toggle reach
    /// the running player through it.
    pub sounds: Rc<RefCell<Option<Sounds>>>,
}
