//! [`TouchTracker`] - the board's live contact bookkeeping.

use super::contact::Contact;
use super::touch::Touch;
use gtk4::gdk::Event;
use gtk4::gdk::EventType;
use parcman_engine::ParcmanEngine;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;
use std::collections::HashMap;
use std::collections::VecDeque;
use std::time::Duration;
use std::time::Instant;

/// How long a still touch may rest before it drops the lure.
const LURE_DWELL: Duration = Duration::from_millis(600);

/// The flick gesture's minimum speed in board pixels per second.
const FLICK_SPEED: f64 = 700.0;

/// How far back the flick velocity's trail samples.
const FLICK_TRAIL: Duration = Duration::from_millis(160);

/// The longest a directional swipe may take to count as an
/// immediate steer rather than a drawn route.
const STEER_SWIPE: Duration = Duration::from_millis(250);

/// Tracks what every contact on the board is doing.
///
/// The first free finger leads pacman's guidance so two hands
/// cannot scribble over each other - a drawn route with the
/// route-drawing power on, the classic pulled string otherwise. A
/// second free finger pairs the two contacts as portal ends (or,
/// with the portal off, as the board twist's handles), and any
/// two free contacts held together dilate time. Contacts
/// landing on a ghost grab it - the powers stay config-gated
/// inside the engine calls. A press while the run idles (`Title`,
/// `GameOver`) starts the run instead. Mouse presses behave like
/// a one-sequence touch so the powers stay testable on a desktop.
#[derive(Debug)]
pub struct TouchTracker {
    /// Every live contact's gesture.
    touches: HashMap<Contact, Touch>,
    /// The contact currently drawing the route - the first free
    /// finger leads.
    lead: Option<Contact>,
    /// The two contacts paired as the portal's ends.
    portal_pair: Option<[Contact; 2]>,
    /// The two contacts twisting the board's view.
    spin_pair: Option<[Contact; 2]>,
    /// The spin pair's last measured finger-to-finger angle.
    spin_angle: RotationRad,
}

impl Default for TouchTracker {
    fn default() -> Self {
        Self {
            touches: HashMap::new(),
            lead: None,
            portal_pair: None,
            spin_pair: None,
            spin_angle: RotationRad::ZERO,
        }
    }
}

impl TouchTracker {
    /// Routes one input event into the engine. Positions arrive in
    /// widget coordinates - the board's pixel layout is surface
    /// space already.
    pub fn handle(&mut self, event: &Event, engine: &mut ParcmanEngine) {
        let point = || event.position().map(|(x, y)| Vec2::<Pixels>::new(x, y));
        match event.event_type() {
            EventType::TouchBegin => self.begin(Contact::Seq(event.event_sequence()), point(), engine),
            EventType::TouchUpdate => self.update(Contact::Seq(event.event_sequence()), point(), engine),
            EventType::TouchEnd | EventType::TouchCancel => self.end(Contact::Seq(event.event_sequence()), engine),
            EventType::ButtonPress => self.begin(Contact::Mouse, point(), engine),
            EventType::MotionNotify => self.update(Contact::Mouse, point(), engine),
            EventType::ButtonRelease => self.end(Contact::Mouse, engine),
            _ => {}
        }
    }

    /// One contact lands: start press first, then the gesture's
    /// classification - ghost grab or route.
    fn begin(&mut self, contact: Contact, point: Option<Vec2<Pixels>>, engine: &mut ParcmanEngine) {
        if !engine.press().is_empty() {
            return;
        }
        let Some(point) = point else { return };
        // The versus seats claim their rim pads first - a pad
        // contact steers its ghost, never a route.
        if let Some(kind) = engine.pad_at(point) {
            self.touches.insert(contact, Touch::Pad { kind });
            engine.pad_drag(kind, point);
            self.sync_slowmo(engine);
            return;
        }
        let ghost = (engine.config().ghost_hold.enabled() || engine.config().ghost_flick.enabled())
            .then(|| engine.ghost_at(point))
            .flatten();
        match ghost {
            Some(kind) => {
                self.touches.insert(
                    contact,
                    Touch::Grab {
                        kind,
                        trail: VecDeque::from([(Instant::now(), point)]),
                    },
                );
                engine.hold_ghost(kind, true);
            }
            None => {
                self.touches.insert(
                    contact.clone(),
                    Touch::Route {
                        pos: point,
                        start: point,
                        down: Instant::now(),
                    },
                );
                if self.lead.is_none() {
                    self.lead = Some(contact.clone());
                }
                // A second free finger pairs the two contacts into
                // the portal's endpoints - or, with that power off,
                // into the board twist's handles.
                let pair = (engine.config().touch_portal.enabled() && self.portal_pair.is_none())
                    .then(|| self.route_contacts().find(|other| *other != contact))
                    .flatten();
                if let Some(other) = pair {
                    self.portal_pair = Some([contact.clone(), other]);
                }
                let spin = (engine.config().board_rotate.enabled() && self.spin_pair.is_none())
                    .then(|| self.route_contacts().find(|other| *other != contact && !self.paired(other)))
                    .flatten();
                if let Some(other) = spin
                    && let (Some(a), Some(b)) = (self.position(&contact), self.position(&other))
                {
                    self.spin_angle = (a - b).direction();
                    self.spin_pair = Some([contact.clone(), other]);
                }
                Self::guide(engine, point);
            }
        }
        self.sync_slowmo(engine);
    }

    /// One contact moves: the leading route draws, grabs trail for
    /// the flick, portal ends reposition.
    fn update(&mut self, contact: Contact, point: Option<Vec2<Pixels>>, engine: &mut ParcmanEngine) {
        let Some(point) = point else { return };
        match self.touches.get_mut(&contact) {
            Some(Touch::Route { pos, .. }) => {
                *pos = point;
                if self.paired(&contact) {
                    self.refresh_portal(engine);
                } else if self.spinning(&contact) {
                    self.refresh_spin(engine);
                } else if self.lead.as_ref() == Some(&contact) {
                    Self::guide(engine, point);
                }
            }
            Some(Touch::Grab { trail, .. }) => {
                let now = Instant::now();
                trail.push_back((now, point));
                while trail.front().is_some_and(|(at, _)| now.duration_since(*at) > FLICK_TRAIL) {
                    trail.pop_front();
                }
            }
            Some(Touch::Pad { kind }) => engine.pad_drag(*kind, point),
            None => {}
        }
        self.sync_slowmo(engine);
    }

    /// One contact lifts: grabs release (a fast swipe flicks),
    /// still long presses drop the lure, quick swipes steer and
    /// quick taps abort the route, pairs dissolve.
    fn end(&mut self, contact: Contact, engine: &mut ParcmanEngine) {
        let was_paired = self.paired(&contact) || self.spinning(&contact);
        match self.touches.remove(&contact) {
            Some(Touch::Route { pos, start, down }) if !was_paired => {
                let deadzone = engine.arena().corridor().as_f64() * 0.45;
                let dwell = down.elapsed();
                let travel = pos.distance_f64(&start);
                if engine.config().ghost_lure.enabled() && dwell >= LURE_DWELL && travel < deadzone {
                    engine.drop_lure(pos);
                } else if dwell < STEER_SWIPE && travel > deadzone {
                    // A fast directional swipe is a panic steer -
                    // abandons the drawn route, like a stick hit.
                    engine.steer(pos - start);
                } else if dwell < LURE_DWELL && travel < deadzone {
                    engine.clear_route();
                }
            }
            Some(Touch::Route { .. }) => {}
            Some(Touch::Grab { kind, trail }) => {
                if engine.config().ghost_flick.enabled()
                    && let Some(&(since, from)) = trail.front()
                    && let Some(&(at, to)) = trail.back()
                {
                    let secs = at.duration_since(since).as_secs_f64();
                    let delta = to - from;
                    if secs > 1e-3 && delta.magnitude_f64() / secs > FLICK_SPEED {
                        engine.flick_ghost(kind, delta);
                    }
                }
                engine.hold_ghost(kind, false);
            }
            Some(Touch::Pad { kind }) => engine.pad_release(kind),
            None => {}
        }
        if self.lead.as_ref() == Some(&contact) {
            self.lead = self.touches.keys().next().cloned();
        }
        if self.paired(&contact) {
            self.portal_pair = None;
        }
        if self.spinning(&contact) {
            self.spin_pair = None;
        }
        self.sync_slowmo(engine);
    }

    /// The leading contact's guidance - a drawn route with the
    /// route-drawing power on, the classic pulled string
    /// otherwise.
    fn guide(engine: &mut ParcmanEngine, point: Vec2<Pixels>) {
        if engine.config().route_drawing.enabled() {
            engine.route_to(point);
        } else {
            engine.steer_toward(point);
        }
    }

    /// Every contact currently drawing a route.
    fn route_contacts(&self) -> impl Iterator<Item = Contact> + '_ {
        self.touches
            .iter()
            .filter(|(_, touch)| matches!(touch, Touch::Route { .. }))
            .map(|(contact, _)| contact.clone())
    }

    /// One contact's current position - route contacts only.
    fn position(&self, contact: &Contact) -> Option<Vec2<Pixels>> {
        match self.touches.get(contact) {
            Some(Touch::Route { pos, .. }) => Some(*pos),
            _ => None,
        }
    }

    /// Whether `contact` is one of the portal's ends.
    fn paired(&self, contact: &Contact) -> bool {
        self.portal_pair.as_ref().is_some_and(|pair| pair.contains(contact))
    }

    /// Whether `contact` is one of the board twist's handles.
    fn spinning(&self, contact: &Contact) -> bool {
        self.spin_pair.as_ref().is_some_and(|pair| pair.contains(contact))
    }

    /// Feeds the board twist from the paired contacts - the angle
    /// the two fingers span turns the whole view.
    fn refresh_spin(&mut self, engine: &mut ParcmanEngine) {
        if let Some([a, b]) = &self.spin_pair
            && let (Some(a), Some(b)) = (self.position(a), self.position(b))
        {
            let angle = (a - b).direction();
            engine.spin_board(self.spin_angle.signed_delta_to(angle));
            self.spin_angle = angle;
        }
    }

    /// Feeds the portal's ends from the paired contacts.
    fn refresh_portal(&self, engine: &mut ParcmanEngine) {
        if let Some([a, b]) = &self.portal_pair
            && let (Some(a), Some(b)) = (self.position(a), self.position(b))
        {
            engine.set_portal(a, b);
        }
    }

    /// Any two free contacts hold the slow motion together.
    fn sync_slowmo(&self, engine: &mut ParcmanEngine) {
        engine.set_slowmo(self.route_contacts().count() >= 2);
    }
}
