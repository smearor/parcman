//! [`Contact`] - one live input contact's identity.

use gtk4::gdk::EventSequence;

/// A contact's identity - a touch sequence or the button-driven
/// mouse.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum Contact {
    /// A real touch sequence.
    Seq(EventSequence),
    /// The mouse - button events carry no sequence.
    Mouse,
}
