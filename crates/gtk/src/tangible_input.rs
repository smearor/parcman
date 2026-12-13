//! [`TangibleTracker`] - steers pacman with tangible objects: the
//! object's surface position leads him like a touch finger.

use parcman_engine::ParcmanEngine;
use parcman_tangibles::DisplayRotation;
use parcman_tangibles::SurfaceFit;
use parcman_tangibles::TangibleId;
use parcman_tangibles::TangibleMessage;
use smearor_commons_geometry::Millimeters;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;
use std::collections::HashSet;

/// Tracks tangibles currently leading pacman.
///
/// Every tracked object leads like a touch: its calibrated surface
/// position is letterboxed onto the board via [`SurfaceFit`] and fed
/// to `steer_toward` - sliding the object across the desk drags
/// pacman through the labyrinth. Objects appearing while the run
/// idles also press-start the game.
#[derive(Debug, Default)]
pub struct TangibleTracker {
    /// The daemon's calibrated surface extent in millimeters - the
    /// mapping waits for it.
    surface_mm: Option<Vec2<Millimeters>>,
    /// The ids seen so far - first appearance presses like a touch.
    seen: HashSet<TangibleId>,
    /// Whether the daemon is currently connected (menu status).
    connected: bool,
}

impl TangibleTracker {
    /// Whether the daemon is currently connected.
    pub fn connected(&self) -> bool {
        self.connected
    }

    /// Routes one [`TangibleMessage`] into pacman steering on
    /// `engine`. `extent` is the drawing surface size in pixels.
    pub fn handle(&mut self, message: &TangibleMessage, extent: Vec2<Pixels>, engine: &mut ParcmanEngine) {
        match *message {
            TangibleMessage::Surface { size } => {
                self.surface_mm = Some(size);
                self.connected = true;
            }
            TangibleMessage::Tracked { id, center, .. } => {
                let Some(point) = self.map(center, extent) else { return };
                if self.seen.insert(id) {
                    // First contact behaves like a touch-press.
                    if !engine.press().is_empty() {
                        return;
                    }
                }
                engine.steer_toward(point);
            }
            TangibleMessage::Lifted { id } => {
                self.seen.remove(&id);
            }
            TangibleMessage::Offline => {
                self.connected = false;
                self.surface_mm = None;
                self.seen.clear();
            }
        }
    }

    /// Maps a millimeter position onto surface pixels - `None` until
    /// the daemon's `Surface` message supplied the calibration.
    fn map(&self, pos: Vec2<Millimeters>, area: Vec2<Pixels>) -> Option<Vec2<Pixels>> {
        self.surface_mm.map(|size_mm| SurfaceFit::new(size_mm, area, DisplayRotation::Deg0).map(pos))
    }
}
