//! The touch input layer - maps multi-touch (and mouse) input on
//! the board onto pacman's route drawing and the touch powers.
//!
//! One contact classifies on touchdown: on a ghost it becomes a
//! grab (hold/flick powers), anywhere else it draws pacman's route.
//! A second free finger pairs the two contacts into the portal's
//! ends; any two free contacts held together dilate time. A long
//! press that never moved drops the level's lure.

mod contact;
mod touch;
mod touch_tracker;

pub use touch_tracker::TouchTracker;
