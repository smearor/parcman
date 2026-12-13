//! [`TouchTracker`] - maps multi-touch (and mouse) input on the
//! board onto pacman's steering.

use gtk4::gdk::Event;
use gtk4::gdk::EventSequence;
use gtk4::gdk::EventType;
use parcman_engine::ParcmanEngine;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;
use std::collections::HashSet;

/// Tracks the touch sequences currently steering pacman.
///
/// The first finger down leads: its position steers pacman like a
/// pulled string (`steer_toward`). Further fingers join the lead -
/// the newest wins on each event, so two hands can hand the lead
/// over without a protocol. A press while the run idles (`Title`,
/// `GameOver`) starts the run instead. Mouse presses behave like a
/// one-sequence touch (desktop development without a touchscreen).
#[derive(Debug, Default)]
pub struct TouchTracker {
    /// Live leading sequences.
    claims: HashSet<EventSequence>,
    /// The mouse's claim - button events carry no sequence.
    mouse: bool,
}

impl TouchTracker {
    /// Routes one input event into pacman steering on `engine`.
    /// Positions arrive in widget coordinates - the board's pixel
    /// layout is surface space already.
    pub fn handle(&mut self, event: &Event, engine: &mut ParcmanEngine) {
        let point = || event.position().map(|(x, y)| Vec2::<Pixels>::new(x, y));
        match event.event_type() {
            EventType::TouchBegin => {
                self.claims.insert(event.event_sequence());
                if let Some(point) = point() {
                    // A touch on the title or game-over board is the
                    // start press; during play it leads pacman.
                    let events = engine.press();
                    if events.is_empty() {
                        engine.steer_toward(point);
                    }
                }
            }
            EventType::TouchUpdate => {
                if self.claims.contains(&event.event_sequence())
                    && let Some(point) = point()
                {
                    engine.steer_toward(point);
                }
            }
            EventType::TouchEnd | EventType::TouchCancel => {
                self.claims.remove(&event.event_sequence());
            }
            EventType::ButtonPress => {
                self.mouse = true;
                if let Some(point) = point() {
                    let events = engine.press();
                    if events.is_empty() {
                        engine.steer_toward(point);
                    }
                }
            }
            EventType::MotionNotify => {
                if self.mouse
                    && let Some(point) = point()
                {
                    engine.steer_toward(point);
                }
            }
            EventType::ButtonRelease => {
                self.mouse = false;
            }
            _ => {}
        }
    }
}
